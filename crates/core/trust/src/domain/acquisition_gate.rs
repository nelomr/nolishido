// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{
    FullPackId, FullPublisherId, KeyId, MetadataKind, MinimumVersions, PackEntry, PackId,
    Publisher, PublisherId, Timestamp, TrustError, TrustRootId, VerifiedPublishersList,
    VerifiedRegistryIndex, VerifiedRoot, Version, VersionedItem,
};
use crate::ports::{Clock, Digest, SeenVersions};

/// What the acquisition gate needs: the update start time, the versions seen and the embedded
/// minimum versions.
pub struct AcquisitionContext<'a> {
    started_at: Timestamp,
    seen_versions: &'a dyn SeenVersions,
    minimums: MinimumVersions,
}

impl<'a> AcquisitionContext<'a> {
    /// The context of one update, which reads `clock` once: every expiry of that update is judged at
    /// that update start time.
    #[must_use]
    pub fn new(
        clock: &'a dyn Clock,
        seen_versions: &'a dyn SeenVersions,
        minimums: MinimumVersions,
    ) -> Self {
        Self {
            started_at: clock.now(),
            seen_versions,
            minimums,
        }
    }

    /// Runs the gate for `candidate` under the trusted `root`, in this order: the root's expiry, the
    /// role of the candidate, the threshold of its current keys among those that signed, the
    /// anti-rollback floor, the candidate's expiry, then the record under each key that signed.
    fn admit(&self, root: &VerifiedRoot, candidate: &Candidate<'_>) -> Result<(), TrustError> {
        let kind = candidate.kind;
        refuse_expired(root.expires_at(), self.started_at, MetadataKind::Root)?;
        let role = root.require_role(kind.role())?;
        if !role.threshold_met_by(candidate.signing_keys) {
            return Err(TrustError::ThresholdNotMet);
        }
        let item = |key: &KeyId| VersionedItem::Metadata {
            root: root.id().clone(),
            kind,
            key: key.clone(),
        };
        let floor = role.version_floor(|key| self.seen_versions.highest(&item(key)))?;
        if self
            .minimum(kind)
            .max(floor)
            .is_some_and(|floor| candidate.version < floor)
        {
            return Err(TrustError::Rollback(kind));
        }
        refuse_expired(candidate.expires_at, self.started_at, kind)?;
        for key in candidate.signing_keys {
            self.seen_versions.record(&item(key), candidate.version)?;
        }
        Ok(())
    }

    /// The embedded minimum of `kind` metadata; root metadata has none.
    fn minimum(&self, kind: MetadataKind) -> Option<Version> {
        match kind {
            MetadataKind::Root => None,
            MetadataKind::PublishersList => self.minimums.publishers_list(),
            MetadataKind::RegistryIndex => self.minimums.registry_index(),
        }
    }
}

/// A verified list or index as the gate judges it: its kind, version and expiry, and the distinct keys
/// that signed it.
struct Candidate<'a> {
    kind: MetadataKind,
    version: Version,
    expires_at: Timestamp,
    signing_keys: &'a [KeyId],
}

/// A verified publishers list that passed the acquisition gate; built only by the gate.
#[derive(Debug)]
pub struct AcquiredPublishersList(VerifiedPublishersList);

impl AcquiredPublishersList {
    /// The id of the trust root this publishers list was verified against.
    #[must_use]
    pub fn root_id(&self) -> &TrustRootId {
        self.0.root_id()
    }

    /// The publisher listed as `id`.
    ///
    /// # Errors
    ///
    /// [`TrustError::PublisherNotListed`] when the list does not hold `id`.
    pub fn require_publisher(&self, id: &PublisherId) -> Result<&Publisher, TrustError> {
        self.0.require_publisher(id)
    }

    /// The full id of the publisher `id`: this list's trust root id paired with `id`. Whether `id`
    /// is listed is checked by [`Self::require_publisher`].
    #[must_use]
    pub fn full_id(&self, id: &PublisherId) -> FullPublisherId {
        FullPublisherId::new(self.root_id().clone(), id.clone())
    }

    /// The verified publishers list this acquired list wraps.
    pub(crate) fn verified(&self) -> &VerifiedPublishersList {
        &self.0
    }
}

/// A verified registry index that passed the acquisition gate, carrying the pin of the publishers
/// list it was verified against; built only by the gate.
#[derive(Debug)]
pub struct AcquiredRegistryIndex(VerifiedRegistryIndex);

impl AcquiredRegistryIndex {
    /// The id of the trust root this registry index was verified against.
    #[must_use]
    pub fn root_id(&self) -> &TrustRootId {
        self.0.root_id()
    }

    /// The pack listed as `id`, `None` when the index does not list it.
    #[must_use]
    pub fn pack(&self, id: &PackId) -> Option<&PackEntry> {
        self.0.pack(id)
    }

    /// The full id of the pack `id`: this index's trust root id paired with `id`. Whether `id` is
    /// listed is checked by [`Self::pack`].
    #[must_use]
    pub fn full_id(&self, id: &PackId) -> FullPackId {
        FullPackId::new(self.root_id().clone(), id.clone())
    }

    /// Accepts `publishers_list` only when it is the acquired publishers list this index pinned (the
    /// same trust root id, then the same version and SHA-256 of its signed payload bytes, computed
    /// by `digest`), so an install pairs the index with the list it was verified against.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when `publishers_list` is bound to another trust root,
    /// [`TrustError::PinMismatch`] when `publishers_list` is another list, and
    /// [`TrustError::DigestUnavailable`] when `digest` cannot compute the SHA-256.
    pub fn require_pinned_list(
        &self,
        publishers_list: &AcquiredPublishersList,
        digest: &dyn Digest,
    ) -> Result<(), TrustError> {
        self.root_id().require_same(publishers_list.root_id())?;
        self.0.pin().check(publishers_list, digest)
    }
}

impl VerifiedPublishersList {
    /// Acquires this publishers list for a new install or update, through the acquisition gate.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when this list was verified against another trust root than
    /// `root`, [`TrustError::Expired`] when `root` or this list is expired,
    /// [`TrustError::RoleNotListed`] when `root` delegates no `publishers` role,
    /// [`TrustError::ThresholdNotMet`] when fewer of the `publishers` keys of `root` signed this list
    /// than their threshold, [`TrustError::Rollback`] when its version is below the embedded minimum
    /// or the highest one that a threshold of those keys has reached,
    /// and [`TrustError::SeenVersionsUnavailable`] when the seen versions cannot be read or written.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredPublishersList, TrustError> {
        self.root_id().require_same(root.id())?;
        context.admit(
            root,
            &Candidate {
                kind: MetadataKind::PublishersList,
                version: self.version(),
                expires_at: self.expires_at(),
                signing_keys: self.signing_keys(),
            },
        )?;
        Ok(AcquiredPublishersList(self))
    }
}

impl VerifiedRegistryIndex {
    /// Acquires this registry index for a new install or update, through the acquisition gate.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when this index was verified against another trust root than
    /// `root`, [`TrustError::Expired`] when `root` or this index is expired,
    /// [`TrustError::RoleNotListed`] when `root` delegates no `registry` role,
    /// [`TrustError::ThresholdNotMet`] when fewer of the `registry` keys of `root` signed this index
    /// than their threshold, [`TrustError::Rollback`] when its version is below the embedded minimum
    /// or the highest one that a threshold of those keys has reached,
    /// and [`TrustError::SeenVersionsUnavailable`] when the seen versions cannot be read or written.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredRegistryIndex, TrustError> {
        self.root_id().require_same(root.id())?;
        context.admit(
            root,
            &Candidate {
                kind: MetadataKind::RegistryIndex,
                version: self.version(),
                expires_at: self.expires_at(),
                signing_keys: self.signing_keys(),
            },
        )?;
        Ok(AcquiredRegistryIndex(self))
    }
}

/// Refuses `kind` metadata as expired when the update start time `started_at` has reached its
/// `expires_at`.
fn refuse_expired(
    expires_at: Timestamp,
    started_at: Timestamp,
    kind: MetadataKind,
) -> Result<(), TrustError> {
    if started_at >= expires_at {
        return Err(TrustError::Expired(kind));
    }
    Ok(())
}
