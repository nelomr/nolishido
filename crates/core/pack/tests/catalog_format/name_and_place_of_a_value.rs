// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Name and place of a value": a piece of a value has the label of its value in the language
//! of the answer, or none, and its path, as the fields of a question type write it.

use serde_json::{Value, json};

use crate::minimal_catalog::declare_languages;
use crate::rendered_answers::{catalog_answering, catalog_with};
use crate::seen_piece::{SeenValue, values_in};

/// The label and the path of each of `values`.
fn names_and_places(values: Vec<SeenValue>) -> Vec<(Option<String>, String)> {
    values
        .into_iter()
        .map(|value| (value.label, value.path))
        .collect()
}

/// The label and the path that a scenario expects.
fn named(label: Option<&str>, path: &str) -> (Option<String>, String) {
    (label.map(str::to_owned), path.to_owned())
}

/// Declares `pt-BR` and `en`, with a list of loans whose value `state` has a label and whose value `title`,
/// of two paths, has none.
fn answer_with_loans(catalog: &mut Value) {
    catalog["catalog_schema"] = json!(2);
    declare_languages(catalog, &["pt-BR", "en"]);
    catalog["types"][0]["answer"] = json!([{
        "rows": "loans",
        "text": { "pt-BR": "{state}: {title}", "en": "{state}: {title}" },
        "values": {
            "state": {
                "path": "state", "as": "text", "label": { "pt-BR": "Situação", "en": "State" }
            },
            "title": { "path": "title", "else": "code", "as": "text" }
        }
    }]);
}

#[test]
fn labels_in_the_language_of_the_answer() {
    let catalog = catalog_with(answer_with_loans).expect("the catalog is accepted");

    // An answer asked in a language that the catalog lacks is in the first one.
    for (asked, label) in [("en", "State"), ("fr", "Situação")] {
        assert_eq!(
            values_in(&catalog, asked, r#"{ "loans": [{ "code": "QA76" }] }"#)
                .map(names_and_places),
            Ok(vec![
                named(Some(label), "loans[].state"),
                named(None, "loans[].title"),
            ]),
            "asked in {asked}"
        );
    }
}

#[test]
fn labels_of_a_group_and_of_a_refusal() {
    let catalog = catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        catalog["kinds"]["branch"] = json!({ "is": "decimal", "hint": { "en": "An amount" } });
        catalog["types"][0]["refusals"] = json!([{
            "over": { "path": "fine", "input": "branch" },
            "answer": [{
                "text": { "en": "{fine}" },
                "values": {
                    "fine": {
                        "path": "fine",
                        "as": "group",
                        "label": { "en": "Fine to pay" },
                        "text": { "en": "{total}" },
                        "values": { "total": { "path": "fine.total", "as": "text" } }
                    }
                }
            }]
        }]);
    })
    .expect("the catalog is accepted");

    // The input given is no number, so the rule applies.
    assert_eq!(
        values_in(&catalog, "en", r#"{ "fine": { "total": 5 } }"#).map(names_and_places),
        Ok(vec![named(Some("Fine to pay"), "fine")])
    );
}

#[test]
fn places_of_rows_without_names() {
    assert_eq!(
        [
            ("hours", ".", r#"{ "hours": [9] }"#),
            (".", ".", "[9]"),
            (".", "title", r#"[{ "title": "Atlas" }]"#),
        ]
        .map(|(rows, path, response)| {
            let catalog = catalog_answering(json!([{
                "rows": rows,
                "text": { "en": "{entry}" },
                "values": { "entry": { "path": path, "as": "text" } }
            }]))
            .expect("the catalog is accepted");
            values_in(&catalog, "en", response).map(names_and_places)
        }),
        ["hours", "[]", "[].title"].map(|path| Ok(vec![named(None, path)]))
    );
}
