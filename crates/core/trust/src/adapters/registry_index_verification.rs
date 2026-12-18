// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_json::parse_signed;
use super::registry_index_json::parse_registry_index;
use crate::domain::{
    AcquiredPublishersList, TrustError, VerifiedRegistryIndex, VerifiedRoot, registry_index_payload,
};
use crate::ports::{Digest, SignatureAlgorithm};

/// Verifies a registry index against the `registry` role of the trusted `root` and its pin
/// against the acquired `publishers_list`, with the signature algorithms available in this build.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type,
/// [`TrustError::Malformed`] when the envelope or the registry index is not well formed,
/// [`TrustError::RoleNotListed`] when `root` delegates no `registry` role,
/// [`TrustError::ThresholdNotMet`] when fewer distinct `registry` keys signed than its threshold,
/// [`TrustError::RootMismatch`] when `publishers_list` was acquired under another trust root,
/// [`TrustError::PinMismatch`] when the index pins another publishers list version or hash, and
/// [`TrustError::DigestUnavailable`] when the digest cannot be computed.
pub fn verify_registry_index(
    envelope: &[u8],
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<VerifiedRegistryIndex, TrustError> {
    let (envelope, unverified) =
        parse_signed(envelope, registry_index_payload, parse_registry_index)?;
    unverified
        .authenticate(envelope, root, algorithms)?
        .pinning(publishers_list, digest)
}
