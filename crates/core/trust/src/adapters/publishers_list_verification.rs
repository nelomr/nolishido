// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_json::parse_signed;
use super::publishers_list_json::parse_publishers_list;
use crate::domain::{TrustError, VerifiedPublishersList, VerifiedRoot, publishers_list_payload};
use crate::ports::{Digest, SignatureAlgorithm};

/// Verifies a publishers list against the `publishers` role of the trusted `root`, with the
/// signature algorithms available in this build.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type,
/// [`TrustError::Malformed`] when the envelope or the publishers list is not well formed,
/// [`TrustError::KeyIdMismatch`] when a publisher key declares another key id than the one computed
/// from its public keys, [`TrustError::DigestUnavailable`] when `digest` cannot compute a key id,
/// [`TrustError::RoleThresholdUnreachable`] when a publisher lists fewer distinct keys than its
/// threshold, [`TrustError::RoleNotListed`] when `root` delegates no `publishers` role, and
/// [`TrustError::ThresholdNotMet`] when fewer distinct `publishers` keys signed than its threshold.
pub fn verify_publishers_list(
    envelope: &[u8],
    root: &VerifiedRoot,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<VerifiedPublishersList, TrustError> {
    let (envelope, unverified) = parse_signed(envelope, publishers_list_payload, |payload| {
        parse_publishers_list(payload, digest)
    })?;
    unverified.verify(envelope, root, algorithms)
}
