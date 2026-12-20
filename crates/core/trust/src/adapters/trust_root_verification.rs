// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_verification::verify_envelope;
#[cfg(feature = "third-party-roots")]
use crate::domain::require_role_in_scope;
use crate::domain::{Role, TrustError, TrustRoot, VerifiedEnvelope, of_reserved_payload_type};
use crate::ports::SignatureAlgorithm;

impl TrustRoot {
    /// Verifies a signed envelope for `role` against this trust root, with the signature
    /// algorithms available in this build; the payload stays opaque.
    ///
    /// # Errors
    ///
    /// With the `third-party-roots` feature, `TrustError::RoleOutOfScope` first when a
    /// third-party root is used for `release`, `licence` or `timestamp`; then
    /// [`TrustError::RoleNotListed`] when this trust root delegates no keys to `role`,
    /// [`TrustError::Malformed`] when the envelope is not well formed,
    /// [`TrustError::ThresholdNotMet`] when fewer distinct keys of `role` signed than its
    /// threshold, and [`TrustError::WrongPayloadType`] when the envelope carries another payload
    /// type than the one reserved for `role`.
    pub fn verify_for(
        &self,
        role: Role,
        envelope: &[u8],
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<VerifiedEnvelope, TrustError> {
        #[cfg(feature = "third-party-roots")]
        require_role_in_scope(self.kind(), role)?;
        let keys = self.root().require_role(role)?;
        let verified = verify_envelope(envelope, keys, algorithms)?;
        of_reserved_payload_type(role, verified)
    }
}
