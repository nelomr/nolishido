// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{
    MetadataKind, MinimumVersions, PackEntry, PackId, Publisher, PublisherId, Timestamp,
    TrustError, TrustRootId, VerifiedPublishersList, VerifiedRegistryIndex, VerifiedRoot,
};
use crate::ports::{Clock, SeenVersions};

/// What the acquisition gate needs: the clock, the versions seen, the trust root they are recorded
/// under and the embedded minimum versions.
pub struct AcquisitionContext<'a> {
    clock: &'a dyn Clock,
    _seen_versions: &'a dyn SeenVersions,
    _root: TrustRootId,
    _minimums: MinimumVersions,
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
            _seen_versions: seen_versions,
            _root: root,
            _minimums: minimums,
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
    /// [`TrustError::Expired`] when `root` or this list is expired.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredPublishersList, TrustError> {
        let now = context.clock.now();
        refuse_expired(root.expires_at(), now, MetadataKind::Root)?;
        refuse_expired(self.expires_at(), now, MetadataKind::PublishersList)?;
        Ok(AcquiredPublishersList(self))
    }
}

impl VerifiedRegistryIndex {
    /// Acquires this registry index for a new install or update, through the acquisition gate.
    ///
    /// # Errors
    ///
    /// [`TrustError::Expired`] when `root` or this index is expired.
    pub fn acquire(
        self,
        root: &VerifiedRoot,
        context: &AcquisitionContext<'_>,
    ) -> Result<AcquiredRegistryIndex, TrustError> {
        let now = context.clock.now();
        refuse_expired(root.expires_at(), now, MetadataKind::Root)?;
        refuse_expired(self.expires_at(), now, MetadataKind::RegistryIndex)?;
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
