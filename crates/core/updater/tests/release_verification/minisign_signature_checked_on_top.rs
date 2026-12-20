// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Minisign signature checked on top": the updater plugin checks the artifact's
//! minisign signature with the minisign public key the verified manifest carries, so the verified
//! update hands on exactly that key.

use serde_json::json;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, with};
use crate::trusted_root::NolishidoRoles;

/// A minisign public key that only this test's manifest carries.
const MANIFEST_MINISIGN_PUBLIC_KEY: &str = "untrusted comment: minisign public key 0A1B2C3D4E5F6071\nRWQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

#[test]
fn verified_update_carries_the_manifests_minisign_public_key() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::bound(
        &roles,
        with(
            manifest(),
            "minisign_public_key",
            json!(MANIFEST_MINISIGN_PUBLIC_KEY),
        ),
    );

    let update = pair
        .verified_at(&roles, NOW)
        .expect("the pair carrying the minisign public key is verified");

    assert_eq!(
        update.minisign_public_key(),
        MANIFEST_MINISIGN_PUBLIC_KEY,
        "the verified update must carry the verified manifest's minisign public key"
    );
}
