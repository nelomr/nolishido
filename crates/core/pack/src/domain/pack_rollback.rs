// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack anti-rollback (G44): the floor is the highest version seen of the full pack id, with no
//! embedded minimum.

use nolishido_trust::{FullPackId, Version, VersionedItem};

use super::PackError;

/// The seen-versions key of the full pack id `full_id`.
pub(crate) fn pack_item(full_id: &FullPackId) -> VersionedItem {
    VersionedItem::Pack {
        root: full_id.root().clone(),
        pack: full_id.id().clone(),
    }
}

/// Accepts `version` unless it is lower than the `highest` version seen; an equal version and a
/// pack never seen are accepted.
///
/// # Errors
///
/// [`PackError::Rollback`] when `version` is lower than `highest`.
pub(crate) fn require_not_rolled_back(
    version: Version,
    highest: Option<Version>,
) -> Result<(), PackError> {
    if highest.is_some_and(|floor| version < floor) {
        Err(PackError::Rollback)
    } else {
        Ok(())
    }
}
