// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Answer lines from the response": an answer is the lines of its blocks, in order, filled
//! with the values of a response that can be read.

use serde_json::{Value, json};

use crate::rendered_answers::{
    catalog_answering, catalog_with, lines_of, lines_of_type, text_lines,
};

#[test]
fn sample_answer() {
    let catalog = catalog_answering(json!([
        { "text": { "en": "Central branch:" } },
        {
            "text": { "en": "Desk {desk} on floor {floor}, open now: {open}" },
            "values": {
                "desk": { "path": "desk.name", "as": "text" },
                "floor": { "path": "desk.floor", "as": "text" },
                "open": { "path": "open", "as": "flag" }
            }
        },
        {
            "rows": "days",
            "text": { "en": "{day}: from {opens}" },
            "values": {
                "day": { "path": "day", "as": "text" },
                "opens": { "path": "opens", "as": "text" }
            }
        },
        {
            "text": { "en": "Next event: {event}" },
            "values": { "event": { "path": "event", "as": "text" } }
        }
    ]))
    .expect("the catalog is accepted");
    let response = r#"{
        "event": "Story hour",
        "days": [{ "day": "Monday", "opens": "09:00" }, { "day": "Tuesday", "opens": "10:30" }],
        "open": true,
        "desk": { "name": "Main", "floor": 2 }
    }"#;

    assert_eq!(
        lines_of(&catalog, response),
        Ok(text_lines(&[
            "Central branch:",
            "Desk Main on floor 2, open now: yes",
            "- Monday: from 09:00",
            "- Tuesday: from 10:30",
            "Next event: Story hour",
        ]))
    );
}

#[test]
fn response_that_cannot_be_read_is_refused() {
    let catalog = catalog_with(|_| {}).expect("the catalog is accepted");
    // The object of the response is the first of the 128 levels.
    let nested = format!(
        r#"{{ "open": true, "shelves": {}{} }}"#,
        "[".repeat(127),
        "]".repeat(127)
    );
    let responses = [
        r#"{ "open": true"#,
        &nested,
        r#"{ "open": true, "books": 1e400 }"#,
        r#"{ "open": true, "note": "\ud800" }"#,
        "\u{FEFF}{ \"open\": true }",
        r#"{ "open": true, "desks": [{ "floor": 1, "floor": 2 }] }"#,
    ];

    assert_eq!(
        responses.map(|response| lines_of(&catalog, response)),
        [
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Response"),
        ]
    );
}

#[test]
fn answer_of_an_unknown_type_is_refused() {
    let catalog = catalog_with(|_| {}).expect("the catalog is accepted");

    assert_eq!(
        [r#"{ "open": true }"#, r#"{ "open": true"#].map(|response| lines_of_type(
            &catalog,
            "branch-events",
            response
        )),
        [Err("Preview.UnknownType"), Err("Preview.UnknownType")]
    );
}

#[test]
fn answer_of_a_listed_only_type_is_refused() {
    let catalog = catalog_with(|catalog| {
        let question_type = &mut catalog["types"][0];
        question_type["listed_only"] = json!(true);
        question_type["inputs"] = json!([]);
        if let Value::Object(members) = question_type {
            members.remove("answer");
        }
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [r#"{ "open": true }"#, r#"{ "open": true"#].map(|response| lines_of(&catalog, response)),
        [Err("Preview.ListedOnly"), Err("Preview.ListedOnly")]
    );
}
