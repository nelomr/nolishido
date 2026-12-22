// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{RoleKeys, SignatureAlgorithm, verify_envelope};

use super::manifest_json::parse_manifest;
use crate::domain::{PackError, VerifiedPack, pack_payload, require_pack_size};

/// Verifies a pack envelope against the publisher's keys, with no registry or publishers metadata,
/// no clock and no network: the load path of an installed pack. The total size is checked first,
/// then the checks follow the DSSE order: the signature before the payload is parsed, then the
/// payload type, then the manifest, its catalog last.
///
/// # Errors
///
/// [`PackError::Oversized`] when the envelope or an asset exceeds its size limit;
/// [`PackError::Trust`] when the envelope is malformed, the publisher's signature threshold is not
/// met or the payload type is not the pack payload type; [`PackError::Malformed`],
/// [`PackError::UnknownFormatVersion`] and [`PackError::MissingSection`] when the manifest breaks
/// the frozen pack manifest; [`PackError::Catalog`] when its catalog breaks the catalog format.
pub fn verify_pack(
    envelope: &[u8],
    publisher: &RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedPack, PackError> {
    require_pack_size(envelope.len())?;
    let verified = verify_envelope(envelope, publisher, algorithms)?;
    let manifest = parse_manifest(pack_payload(&verified)?)?;
    Ok(VerifiedPack::new(manifest))
}
