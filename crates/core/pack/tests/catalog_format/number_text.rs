// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Number text": a number prints as a plain decimal that loses nothing of it, and a string
//! of digits as it was sent.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, lines_of, text_lines};

#[test]
fn numbers_print_as_plain_decimals() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{distance}" },
        "values": { "distance": { "path": "distance", "as": "text" } }
    }]))
    .expect("the catalog is accepted");
    let responses = [
        r#"{ "distance": 143.5 }"#,
        r#"{ "distance": 143.0 }"#,
        r#"{ "distance": 9007199254740993 }"#,
        r#"{ "distance": 0.30000000000000004 }"#,
        r#"{ "distance": 1e21 }"#,
        r#"{ "distance": 585535756665060.2 }"#,
        r#"{ "distance": 5.960464477539063e-8 }"#,
    ];

    assert_eq!(
        responses.map(|response| lines_of(&catalog, response)),
        [
            "143.5",
            "143",
            "9007199254740993",
            "0.30000000000000004",
            "1000000000000000000000",
            "585535756665060.2",
            "0.00000005960464477539063",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn decimal_string_keeps_its_zeros() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{fine}" },
        "values": { "fine": { "path": "fine", "as": "text" } }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        lines_of(&catalog, r#"{ "fine": "0.50" }"#),
        Ok(text_lines(&["0.50"]))
    );
}
