// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{
    MetadataKind, MinimumVersions, PackEntry, PackId, Publisher, PublisherId, Timestamp,
    TrustError, TrustRootId, VerifiedPublishersList, VerifiedRegistryIndex, VerifiedRoot, Version,
    VersionedItem,
};
use crate::ports::{Clock, SeenVersions};

/// What the acquisition gate needs: the clock, the versions seen, the trust root they are recorded
/// under and the embedded minimum versions.
pub struct AcquisitionContext<'a> {
    clock: &'a dyn Clock,
    seen_versions: &'a dyn SeenVersions,
    root: TrustRootId,
    minimums: MinimumVersions,
}

impl<'a> AcquisitionContext<'a> {
    /// The context of one acquisition.
    #[must_use]
    pub fn new(
        clock: &'a dyn Clock,
        seen_versions: &'a dyn SeenVersions,
        root: TrustRootId,
        minimums: MinimumVersions,
    ) -> Self {
        Self {
            clock,
            seen_versions,
            root,
            minimums,
        }
    }

    /// Runs the gate for `kind` metadata at `version` expiring at `expires_at`, in the G16 order: the
    /// trusted root's expiry, the anti-rollback floor, the artefact's expiry, then the record.
    fn admit(
        &self,
        root: &VerifiedRoot,
        kind: MetadataKind,
        version: Version,
        expires_at: Timestamp,
    ) -> Result<(), TrustError> {
        let now = self.clock.now();
        refuse_expired(root.expires_at(), now, MetadataKind::Root)?;
        let item = VersionedItem::Metadata {
            root: self.root.clone(),
            kind,
        };
        let floor = self.minimum(kind).max(self.seen_versions.highest(&item)?);
        if floor.is_some_and(|floor| version < floor) {
            return Err(TrustError::Rollback(kind));
        }
        refuse_expired(expires_at, now, kind)?;
        self.seen_versions.record(&item, version)?;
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

/// A verified publishers list that passed the acquisition gate; built only by the gate.
#[derive(Debug)]
pub struct AcquiredPublishersList(VerifiedPublishersList);

impl AcquiredPublishersList {
    /// The publisher listed as `id`.
    ///
    /// # Errors
    ///
    /// [`TrustError::PublisherNotListed`] when the list does not hold `id`.
    pub fn require_publisher(&self, id: &PublisherId) -> Result<&Publisher, TrustError> {
        self.0.require_publisher(id)
    }
}

/// A verified registry index that passed the acquisition gate; built only by the gate.
#[derive(Debug)]
pub struct AcquiredRegistryIndex(VerifiedRegistryIndex);

impl AcquiredRegistryIndex {
    /// The pack listed as `id`, `None` when the index does not list it.
    #[must_use]
    pub fn pack(&self, id: &PackId) -> Option<&PackEntry> {
        self.0.pack(id)
    }
}

impl VerifiedPublishersList {
    /// Acquires this publishers list for a new install or update, through the acquisition gate.
    ///
    /// # Errors
    ///
    /// [`TrustError::Expired`] when `root` or this list is expired, [`TrustError::Rollback`] when its
    /// version is below the highest seen or the embedded minimum, and
    /// [`TrustError::SeenVersionsUnavailable`] when the seen versions cannot be read or written.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredPublishersList, TrustError> {
        context.admit(
            root,
            MetadataKind::PublishersList,
            self.version(),
            self.expires_at(),
        )?;
        Ok(AcquiredPublishersList(self))
    }
}

impl VerifiedRegistryIndex {
    /// Acquires this registry index for a new install or update, through the acquisition gate.
    ///
    /// # Errors
    ///
    /// [`TrustError::Expired`] when `root` or this index is expired, [`TrustError::Rollback`] when its
    /// version is below the highest seen or the embedded minimum, and
    /// [`TrustError::SeenVersionsUnavailable`] when the seen versions cannot be read or written.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredRegistryIndex, TrustError> {
        context.admit(
            root,
            MetadataKind::RegistryIndex,
            self.version(),
            self.expires_at(),
        )?;
        Ok(AcquiredRegistryIndex(self))
    }
}

/// Refuses `kind` metadata as expired when `now` has reached its `expires_at`.
fn refuse_expired(
    expires_at: Timestamp,
    now: Timestamp,
    kind: MetadataKind,
) -> Result<(), TrustError> {
    if now >= expires_at {
        return Err(TrustError::Expired(kind));
    }
    Ok(())
}
