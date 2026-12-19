// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Install steps 2, 3 and 7 (G40, G59): the envelope and its manifest against the registry entry
//! of the requested pack id.

use nolishido_trust::{PackEntry, PackId, Version};

use super::{EntryField, PackError};

/// The registry entry of the requested pack, when the registry index lists it.
///
/// # Errors
///
/// [`PackError::Revoked`] when `entry` is `None`: the index does not list the requested id.
pub(crate) fn require_entry(entry: Option<&PackEntry>) -> Result<&PackEntry, PackError> {
    entry.ok_or(PackError::Revoked)
}

/// Accepts the envelope bytes when their length is the entry size.
///
/// # Errors
///
/// [`PackError::EntryMismatch`] with [`EntryField::Size`] when `envelope_len` differs.
pub(crate) fn require_entry_size(entry: &PackEntry, envelope_len: usize) -> Result<(), PackError> {
    if u64::try_from(envelope_len).is_ok_and(|len| len == entry.size()) {
        Ok(())
    } else {
        Err(PackError::EntryMismatch(EntryField::Size))
    }
}

/// Accepts the envelope bytes when their SHA-256 is the entry hash.
///
/// # Errors
///
/// [`PackError::EntryMismatch`] with [`EntryField::Sha256`] when `sha256` differs.
pub(crate) fn require_entry_sha256(entry: &PackEntry, sha256: [u8; 32]) -> Result<(), PackError> {
    if sha256 == entry.sha256() {
        Ok(())
    } else {
        Err(PackError::EntryMismatch(EntryField::Sha256))
    }
}

/// Accepts the verified manifest when its id is the requested id, then when its version is the
/// entry version.
///
/// # Errors
///
/// [`PackError::EntryMismatch`] with [`EntryField::Id`] when `manifest_id` is not
/// `requested`, then with [`EntryField::Version`] when `manifest_version` is not the entry
/// version.
pub(crate) fn require_manifest_matches(
    requested: &PackId,
    entry: &PackEntry,
    manifest_id: &PackId,
    manifest_version: Version,
) -> Result<(), PackError> {
    if manifest_id != requested {
        return Err(PackError::EntryMismatch(EntryField::Id));
    }
    if manifest_version != entry.version() {
        return Err(PackError::EntryMismatch(EntryField::Version));
    }
    Ok(())
}
