// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, RoleKeys, SignatureAlgorithm, TrustError, verify_envelope};

use super::manifest_json::parse_manifest;
use crate::domain::{
    LoadRequest, PackError, VerifiedManifest, VerifiedPack, pack_payload, require_built_in_modules,
    require_manifest_matches, require_pack_size, require_sha256,
};

/// Loads an installed pack: verifies the envelope of `request` against what was recorded at install
/// and the publisher's keys, with no registry or publishers metadata, no clock and no network. The
/// total size is checked first, then the SHA-256 against the record, then the envelope and its
/// manifest, its catalog and after it the rules of its members, then the id and the version against the
/// record, and last the modules it requires against those of the request.
///
/// # Errors
///
/// [`PackError::Oversized`] when the envelope, an asset or the number of values of the manifest exceeds
/// its limit;
/// [`PackError::EntryMismatch`] when the SHA-256, the id or the version differs from the record;
/// [`PackError::Trust`] when the digest is unavailable, the envelope is malformed, the publisher's
/// signature threshold is not met or the payload type is not the pack payload type;
/// [`PackError::Malformed`], [`PackError::UnknownFormatVersion`] and [`PackError::MissingSection`]
/// when the manifest breaks the frozen pack manifest; [`PackError::Catalog`] when its catalog breaks
/// the catalog format; [`PackError::Member`] when one of its members breaks its rule;
/// [`PackError::ModuleNotBuiltIn`] when it requires a module that the request does not give as built in.
pub fn verify_pack(
    request: &LoadRequest<'_>,
    digest: &dyn Digest,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedPack, PackError> {
    require_pack_size(request.envelope().len())?;
    let sha256 = sha256_of(request.envelope(), digest)?;
    require_sha256(request.sha256(), sha256)?;
    let verified = verified_pack(request.envelope(), request.publisher_keys(), algorithms)?;
    require_manifest_matches(request.pack(), request.version(), &verified)?;
    require_built_in_modules(verified.manifest().modules(), request.built_in_modules())?;
    Ok(VerifiedPack::new(verified, sha256))
}

/// Verifies a pack envelope against the publisher's keys. The total size is checked first, then the
/// checks follow the DSSE order: the signature before the payload is parsed, then the payload type,
/// then the manifest, with its catalog and after it the rules of its members.
///
/// # Errors
///
/// Those of [`verify_pack`] that need neither a record nor the modules of a build.
pub(super) fn verified_pack(
    envelope: &[u8],
    publisher: &RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedManifest, PackError> {
    require_pack_size(envelope.len())?;
    let verified = verify_envelope(envelope, publisher, algorithms)?;
    let (manifest, catalog) = parse_manifest(pack_payload(&verified)?)?;
    Ok(VerifiedManifest::new(
        manifest,
        catalog,
        verified.signing_keys().to_vec(),
    ))
}

/// The SHA-256 of `envelope`, computed through the `digest` port.
///
/// # Errors
///
/// [`PackError::Trust`] with [`TrustError::DigestUnavailable`] when it cannot be computed.
pub(super) fn sha256_of(envelope: &[u8], digest: &dyn Digest) -> Result<[u8; 32], PackError> {
    digest
        .sha256(envelope)
        .map_err(|_| PackError::Trust(TrustError::DigestUnavailable))
}
