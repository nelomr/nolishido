// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The versions seen of the publishers list and the registry index, one per key that signed: the
//! items under which the `SeenVersions` port keeps them, and a version recorded under each key.

use nolishido_trust::{
    MetadataKind, SeenVersions, SeenVersionsUnavailable, VerifiedRoot, Version, VersionedItem,
};

use crate::signing_key_set::SigningKeySet;

/// The items under which the versions of `kind` signed by each key of `keys` are kept for the
/// trusted `root`.
pub fn seen_items(
    root: &VerifiedRoot,
    kind: MetadataKind,
    keys: &SigningKeySet,
) -> Vec<VersionedItem> {
    keys.key_ids()
        .map(|key| VersionedItem::Metadata {
            root: root.id().clone(),
            kind,
            key,
        })
        .collect()
}

/// Records `version` in `seen_versions` for each of `items`.
pub fn record_each(
    seen_versions: &dyn SeenVersions,
    items: &[VersionedItem],
    version: u64,
) -> Result<(), SeenVersionsUnavailable> {
    items
        .iter()
        .try_for_each(|item| seen_versions.record(item, Version::new(version)))
}
