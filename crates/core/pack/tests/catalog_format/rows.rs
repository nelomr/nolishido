// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rows": a block prints one line per item of an array, ten at most, from either end.

use nolishido_pack::RowsFrom;
use serde_json::json;

use crate::rendered_answers::{catalog_answering, lines_of, text_lines};
use crate::seen_line::SeenLine;

#[test]
fn ten_rows_at_most() {
    let from_the_start = catalog_answering(json!([{
        "rows": "days",
        "text": { "en": "{day}" },
        "values": { "day": { "path": ".", "as": "text" } }
    }]))
    .expect("the catalog is accepted");
    let from_the_end = catalog_answering(json!([{
        "rows": "days",
        "from": "end",
        "text": { "en": "{day}" },
        "values": { "day": { "path": ".", "as": "text" } }
    }]))
    .expect("the catalog is accepted");
    let ten_days = r#"{ "days": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] }"#;
    let twelve_days = r#"{ "days": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] }"#;

    let first_ten = || {
        text_lines(&[
            "- 1", "- 2", "- 3", "- 4", "- 5", "- 6", "- 7", "- 8", "- 9", "- 10",
        ])
    };
    let mut first_ten_of_twelve = first_ten();
    first_ten_of_twelve.push(SeenLine::RowsLeftOut {
        shown: 10,
        total: 12,
        from: RowsFrom::Start,
    });
    let mut last_ten_of_twelve = text_lines(&[
        "- 3", "- 4", "- 5", "- 6", "- 7", "- 8", "- 9", "- 10", "- 11", "- 12",
    ]);
    last_ten_of_twelve.push(SeenLine::RowsLeftOut {
        shown: 10,
        total: 12,
        from: RowsFrom::End,
    });
    assert_eq!(
        [
            (&from_the_start, ten_days),
            (&from_the_start, twelve_days),
            (&from_the_end, twelve_days),
        ]
        .map(|(catalog, response)| lines_of(catalog, response)),
        [
            Ok(first_ten()),
            Ok(first_ten_of_twelve),
            Ok(last_ten_of_twelve),
        ]
    );
}

#[test]
fn empty_and_missing_arrays() {
    let catalog = catalog_answering(json!([
        {
            "rows": "events",
            "unavailable": { "en": "The branch does not publish its events" },
            "text": { "en": "{event}" },
            "values": { "event": { "path": ".", "as": "text" } }
        },
        {
            "rows": "rooms",
            "text": { "en": "{room}" },
            "values": { "room": { "path": ".", "as": "text" } }
        }
    ]))
    .expect("the catalog is accepted");

    assert_eq!(
        [
            r#"{ "events": [], "rooms": [] }"#,
            r#"{ "events": null, "rooms": null }"#,
        ]
        .map(|response| lines_of(&catalog, response)),
        [
            ["none", "none"],
            ["The branch does not publish its events", "not available"],
        ]
        .map(|lines| Ok(text_lines(&lines)))
    );
}

#[test]
fn rows_of_a_response_that_is_an_array() {
    let catalog = catalog_answering(json!([{
        "rows": ".",
        "text": { "en": "{title}" },
        "values": { "title": { "path": "title", "as": "text" } }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        lines_of(&catalog, r#"[{ "title": "Atlas" }, { "title": "Fables" }]"#),
        Ok(text_lines(&["- Atlas", "- Fables"]))
    );
}
