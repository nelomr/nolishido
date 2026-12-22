// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Bounded answers": a response of too many values is refused before it is built, and an
//! answer that prints too many values or bytes before it is whole.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, catalog_with, lines_of, text_lines};

#[test]
fn values_of_a_response_up_to_the_limit() {
    let catalog = catalog_with(|_| {}).expect("the catalog is accepted");

    assert_eq!(
        [99_999, 100_000].map(|zeros| lines_of(&catalog, &json!(vec![0; zeros]).to_string())),
        [
            Ok(text_lines(&["Open now: not available"])),
            Err("Preview.Limit"),
        ]
    );
}

#[test]
fn printed_values_up_to_the_limit() {
    let response = r#"{ "title": "", "shelves": ["a", "b", "c"] }"#;

    assert_eq!(
        ["{shelves}", "{shelves}{shelves}"].map(|text| {
            let catalog = catalog_answering(json!([
                {
                    "text": { "en": "{copy}".repeat(99) },
                    "values": {
                        "copy": {
                            "path": "title",
                            "as": "group",
                            "text": { "en": "{title}".repeat(100) },
                            "values": { "title": { "path": "title", "as": "text" } }
                        }
                    }
                },
                {
                    "text": { "en": text },
                    "values": { "shelves": { "path": "shelves", "as": "list" } }
                }
            ]))
            .expect("the catalog is accepted");
            lines_of(&catalog, response)
        }),
        [Ok(text_lines(&["", "a, b, c"])), Err("Preview.Limit")]
    );
}

#[test]
fn bytes_of_the_lines_up_to_the_limit() {
    let catalog = catalog_with(|catalog| {
        catalog["words"]["centimetres"] = json!({ "en": "cm" });
        catalog["types"][0]["answer"] = json!([{
            "rows": ".",
            "text": { "en": "{note}" },
            "values": { "note": { "path": ".", "as": "text", "unit": "centimetres" } }
        }]);
    })
    .expect("the catalog is accepted");
    let half = "é".repeat(262_142);
    let over_half = format!("{half}a");

    // Only whether the lines are the whole expected ones, so that a failure does not print them.
    assert_eq!(
        [&half, &over_half].map(|second| {
            lines_of(&catalog, &json!([half, second]).to_string()).map(|lines| {
                lines == text_lines(&[&format!("- {half}cm"), &format!("- {second}cm")])
            })
        }),
        [Ok(true), Err("Preview.Limit")]
    );
}
