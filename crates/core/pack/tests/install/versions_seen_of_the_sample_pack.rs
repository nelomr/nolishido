// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The versions seen of the sample pack under the Nolishido root: the item that keeps the highest one,
//! whoever signed it, and a store in which a version signed by the sample publisher has been seen.

use nolishido_trust::{
    InMemorySeenVersions, PackId, SeenVersions as _, TrustError, TrustRootId, Version,
    VersionedItem,
};

use crate::acquired_chain::nolishido_root_id;
use crate::publishers_list_payload::sample_publisher_keys;
use crate::sample_pack::SAMPLE_PACK_ID;

/// The item under which the highest version seen of the sample pack is kept, whoever signed it.
pub fn sample_pack_item() -> Result<VersionedItem, TrustError> {
    nolishido_root_id().map(|root| VersionedItem::Pack {
        root,
        pack: sample_pack_id(),
    })
}

/// A store in which `version` of the sample pack, signed by every key of the sample publisher, has
/// been seen, recorded through the port.
pub fn sample_pack_seen_at(version: u64) -> Result<InMemorySeenVersions, TrustError> {
    let seen = InMemorySeenVersions::default();
    let version = Version::new(version);
    for item in signed_sample_pack_items(&nolishido_root_id()?) {
        seen.record(&item, version)?;
    }
    seen.record(&sample_pack_item()?, version)?;
    Ok(seen)
}

/// The items under which the versions of the sample pack signed by each key of the sample publisher
/// are kept for the trust root `root`.
fn signed_sample_pack_items(root: &TrustRootId) -> Vec<VersionedItem> {
    sample_publisher_keys()
        .key_ids()
        .map(|key| VersionedItem::SignedPack {
            root: root.clone(),
            pack: sample_pack_id(),
            key,
        })
        .collect()
}

fn sample_pack_id() -> PackId {
    PackId::new(SAMPLE_PACK_ID.to_owned())
}
