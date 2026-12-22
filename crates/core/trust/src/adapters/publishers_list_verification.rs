// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::publishers_list_json::parse_publishers_list;
use super::signed_metadata::signed_metadata;
use crate::domain::{MetadataKind, TrustError, VerifiedPublishersList, VerifiedRoot};
use crate::ports::{Digest, SignatureAlgorithm};

/// Verifies a publishers list against the `publishers` role of the trusted `root`, with the
/// signature algorithms available in this build. The signatures are checked before the content of
/// the list is read.
///
/// # Errors
///
/// In this order: [`TrustError::Oversized`] when the envelope has more bytes than
/// [`MetadataKind::byte_limit`], [`TrustError::RoleNotListed`] when `root` delegates no `publishers`
/// role, [`TrustError::Malformed`] when the envelope is not well formed,
/// [`TrustError::ThresholdNotMet`] when fewer distinct `publishers` keys signed than its threshold,
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type,
/// [`TrustError::Malformed`] when the publishers list is not well formed,
/// [`TrustError::KeyIdMismatch`] when a publisher key declares another key id than the one computed
/// from its public keys, [`TrustError::DigestUnavailable`] when `digest` cannot compute a key id, and
/// [`TrustError::RoleThresholdUnreachable`] when a publisher lists fewer distinct keys than its
/// threshold.
pub fn verify_publishers_list(
    envelope: &[u8],
    root: &VerifiedRoot,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<VerifiedPublishersList, TrustError> {
    let signed = signed_metadata(MetadataKind::PublishersList, envelope, root, algorithms)?;
    let content = parse_publishers_list(signed.payload(), digest)?;
    Ok(content.verified(signed, root))
}
