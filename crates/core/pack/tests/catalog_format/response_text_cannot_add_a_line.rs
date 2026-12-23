// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Response text cannot add a line": what a received string holds stays on its line, with
//! its invisible characters in sight.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, catalog_with, lines_of, text_lines};

#[test]
fn hostile_text_stays_on_its_line() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{note} {state}" },
        "values": {
            "note": { "path": "note", "as": "text" },
            "state": { "path": "state", "as": "text" }
        }
    }]))
    .expect("the catalog is accepted");
    let response = json!({ "note": "a\nb\u{202E}c\u{1B}{state}", "state": "open" });

    assert_eq!(
        lines_of(&catalog, &response.to_string()),
        Ok(text_lines(&[r"a b\u202ec\u001b{state} open"]))
    );
}

#[test]
fn escapes_of_hidden_characters() {
    let text = json!({ "path": "note", "as": "text" });
    let words = json!({ "path": "note", "as": "words" });
    let name = json!({ "path": "note", "as": "name", "table": "desks" });
    let place = json!({ "path": "note", "as": "name", "table": "desks", "before": "." });

    assert_eq!(
        [
            (&text, "a\r\nb"),
            (&text, "\r"),
            (&text, "\u{200D}"),
            (&text, "\u{E0001}"),
            (&text, "a\tb"),
            (&words, "on_loan\u{202E}"),
            (&name, "B2\u{202E}"),
            (&place, "B1.\u{202E}4"),
        ]
        .map(|(value, note)| {
            let catalog = catalog_with(|catalog| {
                catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
                catalog["types"][0]["answer"] =
                    json!([{ "text": { "en": "{note}" }, "values": { "note": value } }]);
            })
            .expect("the catalog is accepted");
            lines_of(&catalog, &json!({ "note": note }).to_string())
        }),
        [
            "a b",
            r"\u000d",
            r"\u200d",
            r"\udb40\udc01",
            "a\tb",
            r"on loan\u202e",
            r"B2\u202e",
            r"Main desk.\u202e4",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn escapes_of_other_white_space_and_of_what_shows_nothing() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{note}" },
        "values": { "note": { "path": "note", "as": "text" } }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        [
            "a\u{A0}b",
            "a\u{FE0F}",
            "a\u{E0100}",
            "a\u{3164}b",
            "a\u{17D2}b",
            "a b",
        ]
        .map(|note| lines_of(&catalog, &json!({ "note": note }).to_string())),
        [
            r"a\u00a0b",
            r"a\ufe0f",
            r"a\udb40\udd00",
            r"a\u3164b",
            r"a\u17d2b",
            "a b",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}
