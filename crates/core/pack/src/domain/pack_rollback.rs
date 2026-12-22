// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack anti-rollback: the floor is the highest version of the full pack id that at least the
//! threshold of its publisher's current keys have reached, with no embedded minimum.

use nolishido_trust::{FullPackId, KeyId, Version, VersionedItem};

use super::PackError;

/// The seen-versions key of the full pack id `full_id`, whoever signed the pack.
pub(crate) fn pack_item(full_id: &FullPackId) -> VersionedItem {
    VersionedItem::Pack {
        root: full_id.root().clone(),
        pack: full_id.id().clone(),
    }
}

/// The seen-versions key of the full pack id `full_id` for the packs signed by `key`.
pub(crate) fn signed_pack_item(full_id: &FullPackId, key: &KeyId) -> VersionedItem {
    VersionedItem::SignedPack {
        root: full_id.root().clone(),
        pack: full_id.id().clone(),
        key: key.clone(),
    }
}

/// Accepts `version` unless it is lower than `floor`; an equal version and a pack with no floor are
/// accepted.
///
/// # Errors
///
/// [`PackError::Rollback`] when `version` is lower than `floor`.
pub(crate) fn require_not_rolled_back(
    version: Version,
    floor: Option<Version>,
) -> Result<(), PackError> {
    if floor.is_some_and(|floor| version < floor) {
        Err(PackError::Rollback)
    } else {
        Ok(())
    }
}
