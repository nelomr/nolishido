// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_json::parse_envelope;
use crate::domain::{RoleKeys, TrustError, VerifiedEnvelope, verify_signatures};
use crate::ports::SignatureAlgorithm;

/// Verifies a signed envelope against the keys and threshold of `role`, with the signature
/// algorithms available in this build.
///
/// # Errors
///
/// [`TrustError::Malformed`] when the envelope is not well formed, and
/// [`TrustError::ThresholdNotMet`] when fewer distinct keys of the role signed than its threshold.
pub fn verify_envelope(
    envelope: &[u8],
    role: &RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedEnvelope, TrustError> {
    verify_signatures(parse_envelope(envelope)?, role, algorithms)
}
