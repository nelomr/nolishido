// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_json::parse_envelope;
use super::root_metadata_json::parse_root_metadata;
use crate::domain::{TrustError, VerifiedRoot, root_payload};
use crate::ports::SignatureAlgorithm;

/// Verifies initial root metadata against a threshold of its own `root` keys, with the signature
/// algorithms available in this build.
///
/// # Errors
///
/// [`TrustError::Malformed`] when the envelope or the root metadata is not well formed,
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type,
/// [`TrustError::RoleThresholdUnreachable`] when a role lists fewer keys than its threshold, and
/// [`TrustError::ThresholdNotMet`] when fewer distinct `root` keys signed than its threshold.
pub fn verify_root(
    envelope: &[u8],
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedRoot, TrustError> {
    let envelope = parse_envelope(envelope)?;
    let unverified = parse_root_metadata(root_payload(&envelope)?)?;
    unverified.verify(envelope, algorithms)
}
