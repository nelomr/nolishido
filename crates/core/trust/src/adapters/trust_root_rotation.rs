// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::domain::{TrustError, TrustRoot, TrustRootId, TrustRoots, require_kind_rules};
use crate::ports::{Digest, SignatureAlgorithm};

impl TrustRoots {
    /// Rotates the listed trust root whose trust root id is `id` to the root metadata N+1 that
    /// `envelope` carries, with the signature algorithms available in this build, then checks
    /// the rules of the listed root's kind on root N+1: the primary root delegates every role and
    /// carries no registry location; a third-party root names only `root`, `publishers` and
    /// `registry` and carries a registry location. The listed root is replaced in place, keeping
    /// its trust root id and kind, and returned. Every check runs before the replacement, so a
    /// refused rotation leaves the list unchanged.
    ///
    /// # Errors
    ///
    /// [`TrustError::TrustRootNotListed`] when no listed trust root has the id `id`, then every
    /// refusal of [`crate::VerifiedRoot::rotate`] for the root metadata N+1, then, for the primary
    /// root, [`TrustError::PrimaryRoleMissing`] when root N+1 does not delegate one of the six
    /// roles and [`TrustError::PrimaryRegistryUrl`] when it carries a registry location; with the
    /// `third-party-roots` feature, for a third-party root, `TrustError::RoleOutOfScope` when root
    /// N+1 names `release`, `licence` or `timestamp` and `TrustError::RegistryUrlMissing` when it
    /// carries no registry location.
    pub fn rotate(
        &mut self,
        id: &TrustRootId,
        envelope: &[u8],
        algorithms: &[&dyn SignatureAlgorithm],
        digest: &dyn Digest,
    ) -> Result<&TrustRoot, TrustError> {
        let listed = self.listed_mut(id)?;
        let rotated = listed.root().rotate(envelope, algorithms, digest)?;
        require_kind_rules(listed.kind(), &rotated)?;
        listed.replace_root(rotated);
        Ok(listed)
    }
}
