// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whether a pack is accepted does not depend on the features of `serde_json` that another crate of the
//! build turns on: run with `--features serde_json/arbitrary_precision,serde_json/raw_value` too.

use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::sample_pack::{sample_manifest, signed_pack};
use crate::valid_chain::installed;

#[test]
fn section_with_no_schema_is_judged_the_same_in_every_build() {
    // As many decimals as values fit in the manifest.
    let decimals = signed_sample_pack_with(|manifest| {
        manifest.insert("theme".to_owned(), json!({ "sizes": vec![0.5; 199_974] }));
    })
    .expect("the sample manifest is a JSON object");
    let with_theme = |theme: &str| {
        let mut manifest = sample_manifest().expect("the sample manifest is a JSON object");
        manifest.insert("theme".to_owned(), json!("THEME"));
        signed_pack(&json!(manifest).to_string().replace("\"THEME\"", theme))
    };
    let cases = [
        ("199,974 decimals", decimals, Ok(())),
        (
            "a number too large",
            with_theme(r#"{"size":1e400}"#),
            Err("Malformed.Shape".to_owned()),
        ),
        (
            "the name of a number",
            with_theme(r#"{"size":{"$serde_json::private::Number":1}}"#),
            Ok(()),
        ),
        (
            "the name of a raw value",
            with_theme(r#"{"size":{"$serde_json::private::RawValue":1}}"#),
            Ok(()),
        ),
        (
            "half of a character",
            with_theme(r#"{"size":"\ud800"}"#),
            Err("Malformed.Shape".to_owned()),
        ),
        (
            "a list",
            with_theme("[]"),
            Err("Malformed.Shape".to_owned()),
        ),
    ];

    for (case, envelope, expected) in cases {
        let install = installed(&envelope).expect("the valid chain lists the pack");
        assert_eq!(install, expected, "{case}");
    }
}
