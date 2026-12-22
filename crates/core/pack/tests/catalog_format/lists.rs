// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Lists": the items of an array print joined by a word, each as text or as a name.

use serde_json::json;

use crate::rendered_answers::{catalog_with, lines_of, text_lines};

#[test]
fn items_nested_list_and_empty_list() {
    let catalog = catalog_with(|catalog| {
        catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
        catalog["types"][0]["answer"] = json!([
            {
                "text": { "en": "{subjects}" },
                "values": { "subjects": { "path": "subjects", "as": "list" } }
            },
            {
                "text": { "en": "{shelves}" },
                "values": { "shelves": { "path": "shelves", "as": "list" } }
            },
            {
                "text": { "en": "{events}" },
                "values": { "events": { "path": "events", "as": "list" } }
            },
            {
                "text": { "en": "{desks}" },
                "values": { "desks": { "path": "desks", "as": "list", "table": "desks" } }
            }
        ]);
    })
    .expect("the catalog is accepted");
    let response = r#"{
        "subjects": ["a", 2, null, {}],
        "shelves": ["a", ["b", "c"], []],
        "events": [],
        "desks": ["B1", "a", 2]
    }"#;

    assert_eq!(
        lines_of(&catalog, response),
        Ok(text_lines(&[
            "a, 2, not available, not available",
            "a, b, c, none",
            "none",
            "Main desk, a, not available",
        ]))
    );
}
