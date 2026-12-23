// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rows are told": a line of text says whether it is one item of a list of rows.

use serde_json::{Value, json};

use crate::rendered_answers::catalog_answering;
use crate::seen_piece::{Author, authors_and_texts, pieces_in, words};

/// A block with a row for each item at `path`.
fn rows_at(path: &str) -> Value {
    json!({
        "rows": path,
        "text": { "en": "{entry}" },
        "values": { "entry": { "path": ".", "as": "text" } }
    })
}

/// The text of each line of the answer to `response`, and whether it is a row.
fn texts_and_rows(blocks: Value, response: &Value) -> Result<Vec<(String, bool)>, String> {
    let catalog = catalog_answering(blocks).map_err(|error| error.to_string())?;
    pieces_in(&catalog, "en", &response.to_string())
        .map(|lines| {
            lines
                .into_iter()
                .map(|line| (line.text, line.is_row))
                .collect()
        })
        .map_err(str::to_owned)
}

#[test]
fn which_lines_are_rows() {
    let blocks = json!([
        {
            "text": { "en": "Days of {branch}" },
            "values": { "branch": { "path": "branch", "as": "text" } }
        },
        rows_at("days"),
        rows_at("events")
    ]);
    let twelve_days: Vec<u8> = (1..=12).collect();
    let response = json!({ "branch": "central", "days": twelve_days, "events": [] });

    let heading = ("Days of central".to_owned(), false);
    let ten_days = (1..=10).map(|day| (format!("- {day}"), true));
    let no_events = ("none".to_owned(), false);
    assert_eq!(
        texts_and_rows(blocks, &response),
        Ok([heading]
            .into_iter()
            .chain(ten_days)
            .chain([no_events])
            .collect())
    );
}

#[test]
fn line_of_a_missing_list_is_words_and_no_row() {
    let mut events = rows_at("events");
    events["unavailable"] = json!({ "en": "The branch does not publish its events" });
    let blocks = json!([events, rows_at("rooms")]);
    let catalog = catalog_answering(blocks.clone()).expect("the catalog is accepted");

    let texts = ["The branch does not publish its events", "not available"];
    let pieces: Vec<Vec<(Author, String)>> = texts.map(|text| vec![words(text)]).into();
    assert_eq!(
        (
            authors_and_texts(&catalog, "{}"),
            texts_and_rows(blocks, &json!({}))
        ),
        (
            Ok(pieces),
            Ok(texts.map(|text| (text.to_owned(), false)).into())
        )
    );
}
