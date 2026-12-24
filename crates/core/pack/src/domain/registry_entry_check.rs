// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The envelope and its manifest against what is expected of them: the registry entry of the
//! requested pack id at install (steps 2, 3 and 7), the record of the installed pack at load.

use nolishido_trust::{PackEntry, PackId, Version};

use super::{EntryField, PackError, VerifiedManifest};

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
        Err(PackError::EntryMismatch {
            field: EntryField::Size,
        })
    }
}

/// Accepts the envelope bytes when their SHA-256 is the `expected` one.
///
/// # Errors
///
/// [`PackError::EntryMismatch`] with [`EntryField::Sha256`] when `sha256` differs.
pub(crate) fn require_sha256(expected: [u8; 32], sha256: [u8; 32]) -> Result<(), PackError> {
    if sha256 == expected {
        Ok(())
    } else {
        Err(PackError::EntryMismatch {
            field: EntryField::Sha256,
        })
    }
}

/// Accepts the `verified` manifest when its id is `pack`, then when its version is `version`.
///
/// # Errors
///
/// [`PackError::EntryMismatch`] with [`EntryField::Id`] when the manifest id is not `pack`, then
/// with [`EntryField::Version`] when the manifest version is not `version`.
pub(crate) fn require_manifest_matches(
    pack: &PackId,
    version: Version,
    verified: &VerifiedManifest,
) -> Result<(), PackError> {
    if verified.manifest().id() != pack {
        return Err(PackError::EntryMismatch {
            field: EntryField::Id,
        });
    }
    if verified.manifest().version() != version {
        return Err(PackError::EntryMismatch {
            field: EntryField::Version,
        });
    }
    Ok(())
}
