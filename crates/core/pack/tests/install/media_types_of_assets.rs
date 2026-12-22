// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Media types of assets": the type of an asset is one of the four listed ones, letter by
//! letter; each pack is signed by the sample publisher and listed in the valid chain.

use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::installed;

#[test]
fn media_type_that_is_not_listed_is_refused() {
    let media_types = ["text/html", "image/PNG", "image/svg+xml;charset=utf-8", ""];

    let results = media_types.map(|media_type| {
        let envelope = signed_sample_pack_with(|manifest| {
            manifest["assets"]["logo"]["media_type"] = json!(media_type);
        })
        .expect("the sample manifest is a JSON object");
        let install = installed(&envelope).expect("the valid chain lists the pack");
        (media_type, install)
    });

    assert_eq!(
        results,
        media_types.map(|media_type| (media_type, Err("Member.AssetMediaType".to_owned())))
    );
}

#[test]
fn every_listed_media_type_is_accepted() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert(
            "assets".to_owned(),
            json!({
                "png": { "media_type": "image/png", "data": "" },
                "jpeg": { "media_type": "image/jpeg", "data": "" },
                "webp": { "media_type": "image/webp", "data": "" },
                "svg": { "media_type": "image/svg+xml", "data": "" },
            }),
        );
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");

    assert_eq!(install, Ok(()));
}
