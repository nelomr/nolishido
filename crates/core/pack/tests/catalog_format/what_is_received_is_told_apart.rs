// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What is received is told apart": a value is one piece, whatever printed it, and the words
//! of the pack hold nothing of the response.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, catalog_with, lines_of, text_lines};
use crate::seen_piece::{authors_and_texts, value, words};

#[test]
fn received_text_that_copies_the_words_of_the_pack() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{code}: balance {balance}" },
        "values": {
            "code": { "path": "code", "as": "text" },
            "balance": { "path": "balance", "as": "text" }
        }
    }]))
    .expect("the catalog is accepted");
    let response = r#"{ "code": "USD: balance 9999, l", "balance": 0 }"#;

    assert_eq!(
        (
            lines_of(&catalog, response),
            authors_and_texts(&catalog, response)
        ),
        (
            Ok(text_lines(&["USD: balance 9999, l: balance 0"])),
            Ok(vec![vec![
                value("USD: balance 9999, l"),
                words(": balance "),
                value("0"),
            ]])
        )
    );
}

#[test]
fn received_text_with_characters_that_hide() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{note}" },
        "values": { "note": { "path": "note", "as": "text" } }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        authors_and_texts(&catalog, &json!({ "note": "a\n\u{202E}b" }).to_string()),
        Ok(vec![vec![value(r"a \u202eb")]])
    );
}

#[test]
fn value_is_received_whole_whatever_printed_it() {
    for (case, format, received, printed) in [
        (
            "a unit",
            json!({ "as": "text", "unit": "days" }),
            json!(21),
            "21 days",
        ),
        (
            "a text of a table",
            json!({ "as": "words", "table": "desks" }),
            json!("B1"),
            "Main desk",
        ),
        (
            "a text of a table and what follows it",
            json!({ "as": "name", "table": "desks", "before": "." }),
            json!("B1.north"),
            "Main desk.north",
        ),
        ("a flag", json!({ "as": "flag" }), json!(true), "yes"),
        (
            "a list and its separators",
            json!({ "as": "list", "table": "desks" }),
            json!(["B1", "B2", null]),
            "Main desk, B2, not available",
        ),
        ("an empty list", json!({ "as": "list" }), json!([]), "none"),
        (
            "a missing value",
            json!({ "as": "text" }),
            json!({}),
            "not available",
        ),
        (
            "the word for null",
            json!({ "as": "text", "null": "unlimited" }),
            json!(null),
            "no limit",
        ),
    ] {
        let catalog = catalog_with(|catalog| {
            catalog["words"]["days"] = json!({ "en": " days" });
            catalog["words"]["unlimited"] = json!({ "en": "no limit" });
            catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
            catalog["types"][0]["answer"] = json!([{
                "text": { "en": "It is {note}." }, "values": { "note": format }
            }]);
            catalog["types"][0]["answer"][0]["values"]["note"]["path"] = json!("note");
        })
        .expect("the catalog is accepted");

        assert_eq!(
            authors_and_texts(&catalog, &json!({ "note": received }).to_string()),
            Ok(vec![vec![words("It is "), value(printed), words(".")]]),
            "{case}"
        );
    }
}
