// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Answer lines from the response": an answer is the lines of its blocks, in order, filled
//! with the values of a response that can be read.

use serde_json::{Value, json};

use crate::rendered_answers::{catalog_with, lines_of, lines_of_type};
use crate::sample_previews::{sample_catalog, sample_previews};
use crate::seen_line::seen_lines;

#[test]
fn sample_answer() {
    let catalog = sample_catalog().expect("the sample catalog is accepted");
    let cases = sample_previews().expect("the previews are read").answers;

    let answers: Vec<_> = cases
        .iter()
        .map(|case| {
            let answer = case
                .rendered(&catalog, &case.language)
                .map(|answer| (answer.language, answer.refused, seen_lines(answer.lines)))
                .map_err(|error| error.code());
            (&case.response, answer)
        })
        .collect();
    let expected: Vec<_> = cases
        .iter()
        .map(|case| {
            let answer = Ok((case.language.clone(), case.refused, case.lines()));
            (&case.response, answer)
        })
        .collect();

    assert_eq!(answers, expected);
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
