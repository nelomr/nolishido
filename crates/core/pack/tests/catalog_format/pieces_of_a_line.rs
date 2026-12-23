// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Pieces of a line": a line of text also comes as the words of the pack and the values, in
//! order, which joined are the line.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, catalog_with};
use crate::sample_previews::{sample_catalog, sample_previews};
use crate::seen_line::SeenLine;
use crate::seen_piece::{
    SeenLineOfText, SeenPiece, authors_and_texts, lines_of_text, value, words,
};

/// The faults of the pieces of `line`: nothing when, joined, they are its text, no words are empty and none
/// follow other words.
fn faults(line: &SeenLineOfText) -> Vec<&'static str> {
    let is_words = |piece: &SeenPiece| matches!(piece, SeenPiece::Words(_));
    let joined: String = line.pieces.iter().map(SeenPiece::text).collect();
    [
        (joined != line.text, "the pieces are not the text"),
        (
            line.pieces.contains(&SeenPiece::Words(String::new())),
            "words are empty",
        ),
        (
            line.pieces.windows(2).any(|pair| pair.iter().all(is_words)),
            "words follow words",
        ),
    ]
    .into_iter()
    .filter_map(|(is_fault, fault)| is_fault.then_some(fault))
    .collect()
}

#[test]
fn sentence_with_two_values() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "Branch {branch} has {count} loans." },
        "values": {
            "branch": { "path": "branch", "as": "text" },
            "count": { "path": "count", "as": "text" }
        }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        authors_and_texts(&catalog, r#"{"branch":"central","count":3}"#),
        Ok(vec![vec![
            words("Branch "),
            value("central"),
            words(" has "),
            value("3"),
            words(" loans."),
        ]])
    );
}

#[test]
fn values_side_by_side_empty_and_at_the_ends() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "{a}{b}{a}" },
        "values": {
            "a": { "path": "a", "as": "text" },
            "b": { "path": "b", "as": "text" }
        }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        authors_and_texts(&catalog, r#"{ "a": "x", "b": "" }"#),
        Ok(vec![vec![value("x"), value(""), value("x")]])
    );
}

#[test]
fn group_is_one_value() {
    let catalog = catalog_answering(json!([{
        "text": { "en": "Loan: {loan}" },
        "values": {
            "loan": {
                "path": "loan",
                "as": "group",
                "text": { "en": "{value} {unit}" },
                "values": {
                    "value": { "path": "loan.value", "as": "text" },
                    "unit": { "path": "loan.unit", "as": "text" }
                }
            }
        }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        authors_and_texts(&catalog, r#"{ "loan": { "value": 5, "unit": "days" } }"#),
        Ok(vec![vec![words("Loan: "), value("5 days")]])
    );
}

#[test]
fn rows_and_an_empty_list() {
    let catalog = catalog_with(|catalog| {
        catalog["tables"] = json!({ "states": { "on_loan": { "en": "On loan" } } });
        catalog["types"][0]["answer"] = json!([{
            "rows": "loans",
            "text": { "en": "{title}: {state}" },
            "values": {
                "title": { "path": "title", "as": "text" },
                "state": { "path": "state", "as": "words", "table": "states" }
            }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            r#"{ "loans": [{ "title": "Dune", "state": "on_loan" }] }"#,
            r#"{ "loans": [] }"#,
        ]
        .map(|response| authors_and_texts(&catalog, response)),
        [
            Ok(vec![vec![
                words("- "),
                value("Dune"),
                words(": "),
                value("On loan"),
            ]]),
            Ok(vec![vec![words("none")]]),
        ]
    );
}

#[test]
fn words_that_start_a_row_are_one_piece_with_its_mark() {
    let catalog = catalog_answering(json!([{
        "rows": "days",
        "text": { "en": "Day {day}" },
        "values": { "day": { "path": ".", "as": "text" } }
    }]))
    .expect("the catalog is accepted");

    assert_eq!(
        authors_and_texts(&catalog, r#"{ "days": [1] }"#),
        Ok(vec![vec![words("- Day "), value("1")]])
    );
}

#[test]
fn pieces_of_every_recorded_answer_are_its_text() {
    let catalog = sample_catalog().expect("the sample catalog is accepted");
    let cases = sample_previews().expect("the previews are read").answers;

    let found: Vec<_> = cases
        .iter()
        .map(|case| {
            case.rendered(&catalog, &case.language)
                .map(lines_of_text)
                .map(|lines| {
                    lines
                        .into_iter()
                        .map(|line| (faults(&line), SeenLine::Text(line.text)))
                        .collect::<Vec<_>>()
                })
                .map_err(|error| error.code())
        })
        .collect();
    let recorded: Vec<_> = cases
        .iter()
        .map(|case| {
            let lines = case.lines().into_iter();
            Ok(lines
                .filter(|line| matches!(line, SeenLine::Text(_)))
                .map(|line| (Vec::new(), line))
                .collect::<Vec<_>>())
        })
        .collect();

    assert_eq!(found, recorded);
}
