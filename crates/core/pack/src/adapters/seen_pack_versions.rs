// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The versions seen of a pack, read and recorded through the `SeenVersions` port.

use nolishido_trust::{FullPackId, RoleKeys, SeenVersions, TrustError};

use crate::domain::{PackError, SeenPack, VerifiedManifest, pack_item, signed_pack_item};

/// What `seen` holds of the pack `full_id`, whose publisher lists the keys and threshold `publisher`.
///
/// # Errors
///
/// [`PackError::Trust`] with [`TrustError::SeenVersionsUnavailable`] when a version cannot be read.
pub(super) fn seen_pack(
    full_id: &FullPackId,
    publisher: &RoleKeys,
    seen: &dyn SeenVersions,
) -> Result<SeenPack, PackError> {
    let highest = seen
        .highest(&pack_item(full_id))
        .map_err(TrustError::from)?;
    let floor = publisher
        .version_floor(|key| seen.highest(&signed_pack_item(full_id, key)))
        .map_err(TrustError::from)?;
    Ok(SeenPack { highest, floor })
}

/// Records the version of the pack of `verified` in `seen` for `full_id`: under each key that signed it
/// first, and whoever signed it last, so a pack does not look seen until every key has its version.
///
/// # Errors
///
/// [`PackError::Trust`] with [`TrustError::SeenVersionsUnavailable`] when a version cannot be written.
pub(super) fn record_pack(
    full_id: &FullPackId,
    verified: &VerifiedManifest,
    seen: &dyn SeenVersions,
) -> Result<(), PackError> {
    let version = verified.manifest().version();
    for key in verified.signing_keys() {
        seen.record(&signed_pack_item(full_id, key), version)
            .map_err(TrustError::from)?;
    }
    seen.record(&pack_item(full_id), version)
        .map_err(TrustError::from)?;
    Ok(())
}
