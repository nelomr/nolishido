// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rules of the members come after the catalog": a pack with an earlier fault keeps the code
//! of that fault, and the rules apply at load too; each pack is signed by the sample publisher.

use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::loaded;
use crate::valid_chain::installed;

#[test]
fn earlier_fault_wins_over_a_rule_of_a_member() {
    let empty_catalog = signed_sample_pack_with(|manifest| {
        manifest.insert("id".to_owned(), json!("../x"));
        manifest.insert("catalog".to_owned(), json!({}));
    })
    .expect("the sample manifest is a JSON object");
    let data_without_padding = signed_sample_pack_with(|manifest| {
        manifest.insert("id".to_owned(), json!("../x"));
        // "Sample asset." in standard base64 without its "==" padding.
        manifest["assets"]["logo"]["data"] = json!("U2FtcGxlIGFzc2V0Lg");
    })
    .expect("the sample manifest is a JSON object");

    let catalog_install = installed(&empty_catalog).expect("the valid chain lists the pack");
    let asset_install = installed(&data_without_padding).expect("the valid chain lists the pack");

    assert_eq!(
        [
            ("an empty catalog", catalog_install),
            ("an asset that is not strict base64", asset_install),
        ],
        [
            ("an empty catalog", Err("Catalog.Shape".to_owned())),
            (
                "an asset that is not strict base64",
                Err("Malformed.Base64".to_owned())
            ),
        ]
    );
}

#[test]
fn installed_pack_that_breaks_a_rule_is_refused_at_load() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert(
            "api".to_owned(),
            json!({ "hosts": ["api.example.org:443"] }),
        );
    })
    .expect("the sample manifest is a JSON object");

    let load = loaded(&envelope).expect("the publishers list lists the publisher");

    assert_eq!(load, Err("Member.ApiHost".to_owned()));
}
