// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Ids and asset names of the manifest": the id, the publisher, the required modules and
//! the names of the assets follow the rule of an id; each pack is signed with the keys that the
//! publishers list gives its publisher and is listed in the registry index.

use serde_json::{Value, json};

use crate::acquired_chain::installed_from;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::sample_pack::{SAMPLE_API_HOST, SAMPLE_PUBLISHER_ID};
use crate::valid_chain::ValidChain;

const MALFORMED_ID: &str = "../x";

#[test]
fn malformed_ids_are_refused() {
    let asset = json!({ "media_type": "image/png", "data": "" });
    let cases: [(&str, Value, &str, &str); 4] = [
        ("id", json!(MALFORMED_ID), SAMPLE_PUBLISHER_ID, "Member.Id"),
        (
            "publisher",
            json!(MALFORMED_ID),
            MALFORMED_ID,
            "Member.Publisher",
        ),
        (
            "required_modules",
            json!([MALFORMED_ID]),
            SAMPLE_PUBLISHER_ID,
            "Member.RequiredModule",
        ),
        (
            "assets",
            json!({ MALFORMED_ID: asset }),
            SAMPLE_PUBLISHER_ID,
            "Member.AssetName",
        ),
    ];

    let results = cases.each_ref().map(|(member, value, publisher, _)| {
        let envelope = signed_sample_pack_with(|manifest| {
            manifest.insert((*member).to_owned(), value.clone());
        })
        .expect("the sample manifest is a JSON object");
        let install = installed_from(publisher, SAMPLE_API_HOST, &envelope)
            .expect("the publishers list lists the publisher");
        (*member, install)
    });

    assert_eq!(
        results,
        cases.map(|(member, _, _, code)| (member, Err(code.to_owned())))
    );
}

#[test]
fn longest_id_is_accepted() {
    // 64 characters: 10, then 54.
    let module = format!("module-1._{}", "a".repeat(54));
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("required_modules".to_owned(), json!([module]));
    })
    .expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install_built_with(&module, &envelope);

    assert!(
        result.is_ok(),
        "expected the install accepted, got {result:?}"
    );
}
