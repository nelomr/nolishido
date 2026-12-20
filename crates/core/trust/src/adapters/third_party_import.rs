// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg(feature = "third-party-roots")]

use super::root_verification::verify_root;
use crate::domain::{
    TrustError, TrustRoot, TrustRootId, TrustRoots, require_confirmed_fingerprint,
    require_named_roles_in_scope, require_registry_url,
};
use crate::ports::{Digest, SignatureAlgorithm};

impl TrustRoots {
    /// Imports the third-party root metadata that `envelope` carries, with the fingerprint the
    /// user confirmed out of band, and adds it to the list as a third-party root. Every check runs
    /// before the root is added, so a refused import leaves the list unchanged.
    ///
    /// # Errors
    ///
    /// Every refusal of [`crate::verify_root`] for the root metadata, then
    /// [`TrustError::FingerprintMismatch`] when `confirmed` is not its trust root id, then
    /// [`TrustError::RoleOutOfScope`] when it names `release`, `licence` or `timestamp`, then
    /// [`TrustError::RegistryUrlMissing`] when it carries no `registry_url`, then
    /// [`TrustError::TrustRootAlreadyListed`] when its trust root id is already listed, the
    /// primary root's included.
    pub fn import(
        &mut self,
        envelope: &[u8],
        confirmed: &TrustRootId,
        algorithms: &[&dyn SignatureAlgorithm],
        digest: &dyn Digest,
    ) -> Result<&TrustRoot, TrustError> {
        let root = verify_root(envelope, algorithms, digest)?;
        require_confirmed_fingerprint(&root, confirmed)?;
        require_named_roles_in_scope(&root)?;
        require_registry_url(&root)?;
        self.require_unlisted(root.id())?;
        Ok(self.add_third_party(root))
    }
}
