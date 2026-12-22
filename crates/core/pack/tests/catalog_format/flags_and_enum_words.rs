// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Flags and enum words": a flag prints a word, and an enum value the text of its table or
//! itself with spaces.

use serde_json::json;

use crate::rendered_answers::{catalog_with, lines_of, text_lines};

#[test]
fn flag_prints_a_word() {
    let catalog = catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["text"] = json!({ "en": "{open}" });
    })
    .expect("the catalog is accepted");
    let responses = [
        r#"{ "open": true }"#,
        r#"{ "open": false }"#,
        r#"{ "open": "true" }"#,
    ];

    assert_eq!(
        responses.map(|response| lines_of(&catalog, response)),
        ["yes", "no", "not available"].map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn enum_value_prints_its_words() {
    let catalog = catalog_with(|catalog| {
        catalog["tables"] = json!({ "states": { "on_loan": { "en": "Lent to a reader" } } });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{state}" },
            "values": { "state": { "path": "state", "as": "words", "table": "states" } }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            r#"{ "state": "on_loan" }"#,
            r#"{ "state": "in_the_archive" }"#
        ]
        .map(|response| lines_of(&catalog, response)),
        ["Lent to a reader", "in the archive"].map(|line| Ok(text_lines(&[line])))
    );
}
