// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Second path": a value with `else` is read from there when its first path has no value,
//! and the member read last decides what prints.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, catalog_with, lines_of, text_lines};

#[test]
fn second_path_when_the_first_has_no_value() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{title}" },
        "values": { "title": { "path": "short_title", "else": "title", "as": "text" } }
    }]))
    .expect("the catalog is accepted");
    let responses = [
        r#"{ "title": "Atlas of the coast" }"#,
        r#"{ "short_title": null, "title": "Atlas of the coast" }"#,
        r#"{ "short_title": {}, "title": "Atlas of the coast" }"#,
        r#"{ "short_title": "Atlas", "title": "Atlas of the coast" }"#,
    ];

    assert_eq!(
        responses.map(|response| lines_of(&catalog, response)),
        [
            "Atlas of the coast",
            "Atlas of the coast",
            "Atlas of the coast",
            "Atlas",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn word_of_the_member_read_last() {
    let catalog = catalog_with(|catalog| {
        catalog["words"]["untitled"] = json!({ "en": "untitled" });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{title}" },
            "values": {
                "title": {
                    "path": "short_title", "else": "title", "as": "text", "null": "untitled"
                }
            }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [r#"{ "title": null }"#, r#"{ "short_title": null }"#]
            .map(|response| lines_of(&catalog, response)),
        ["untitled", "not available"].map(|line| Ok(text_lines(&[line])))
    );
}
