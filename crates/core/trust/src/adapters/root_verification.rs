// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_json::parse_signed;
use super::root_metadata_json::parse_root_metadata;
use crate::domain::{
    MetadataKind, SignedEnvelope, TrustError, UnverifiedRoot, VerifiedRoot, root_payload,
};
use crate::ports::{Digest, SignatureAlgorithm};

/// Verifies initial root metadata against a threshold of its own `root` keys, with the signature
/// algorithms available in this build.
///
/// # Errors
///
/// [`TrustError::Oversized`] first when the envelope has more bytes than
/// [`MetadataKind::byte_limit`], [`TrustError::Malformed`] when the envelope or the root metadata is
/// not well formed, [`TrustError::WrongPayloadType`] when the envelope carries another payload type,
/// [`TrustError::KeyIdMismatch`] when a key declares another key id than the one computed from its
/// public keys, [`TrustError::RoleThresholdUnreachable`] when a role lists fewer keys than its
/// threshold, [`TrustError::ThresholdNotMet`] when fewer distinct `root` keys signed than its
/// threshold, [`TrustError::RegistryUrlNotHttps`] when its `registry_url` is not an HTTPS URL with a
/// host and no user information, and [`TrustError::DigestUnavailable`] when `digest` cannot compute
/// a key id or the trust root id. The trust root id is computed last, from the `root` key ids and
/// threshold.
pub fn verify_root(
    envelope: &[u8],
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<VerifiedRoot, TrustError> {
    let (envelope, unverified) = parse_root(envelope, digest)?;
    unverified.verify(envelope, algorithms, digest)
}

impl VerifiedRoot {
    /// Rotates to the root metadata N+1 that `envelope` carries, with the signature algorithms
    /// available in this build; a refused rotation leaves this trusted root intact, and the
    /// rotated root keeps this root's trust root id.
    ///
    /// # Errors
    ///
    /// [`TrustError::Oversized`], [`TrustError::Malformed`], [`TrustError::WrongPayloadType`],
    /// [`TrustError::KeyIdMismatch`], [`TrustError::DigestUnavailable`] and
    /// [`TrustError::RoleThresholdUnreachable`] as [`verify_root`] for the root metadata N+1,
    /// [`TrustError::ThresholdNotMet`] when fewer distinct root N or root N+1 `root` keys signed
    /// than their thresholds, [`TrustError::RootVersionNotNext`] when the version is not
    /// exactly N+1, and [`TrustError::RegistryUrlNotHttps`] as [`verify_root`] for the root
    /// metadata N+1, whose registry location the rotated root carries.
    pub fn rotate(
        &self,
        envelope: &[u8],
        algorithms: &[&dyn SignatureAlgorithm],
        digest: &dyn Digest,
    ) -> Result<VerifiedRoot, TrustError> {
        let (envelope, unverified) = parse_root(envelope, digest)?;
        unverified.rotate_from(self, envelope, algorithms)
    }
}

/// Parses `envelope`, within the limit of root metadata, and the root metadata it carries, its
/// declared key ids checked through `digest` and its signatures not checked yet.
fn parse_root(
    envelope: &[u8],
    digest: &dyn Digest,
) -> Result<(SignedEnvelope, UnverifiedRoot), TrustError> {
    MetadataKind::Root.require_within_limit(envelope.len())?;
    parse_signed(envelope, root_payload, |payload| {
        parse_root_metadata(payload, digest)
    })
}
