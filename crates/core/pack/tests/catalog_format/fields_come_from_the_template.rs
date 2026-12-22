// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Fields come from the template": the fields of a question type are the paths the values of
//! its answer read, each once, in the order of their placeholders in the first declared language.

use nolishido_pack::answer_fields;
use serde_json::{Value, json};

use crate::minimal_catalog::{append_query_input, declare_languages};
use crate::rendered_answers::catalog_with;

/// The fields of the question type of the minimal catalog changed by `edit`, or the refusal of the
/// catalog or of the listing, with its code.
fn fields_after(edit: impl FnOnce(&mut Value)) -> Result<Vec<String>, String> {
    let catalog = catalog_with(edit).map_err(|error| error.to_string())?;
    answer_fields(&catalog, "branch-hours").map_err(|error| error.to_string())
}

/// The fields a scenario expects.
fn fields(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// An answer about the loans of a reader: a text block, a rows block with `if_present` and a value with
/// `else`, and a block with a group and a path already read.
fn answer_about_loans() -> Value {
    json!([
        {
            "text": { "en": "{reader} has {count} books on loan" },
            "values": {
                "reader": { "path": "reader.name", "as": "text" },
                "count": { "path": "count", "as": "text" }
            }
        },
        {
            "rows": "loans",
            "if_present": "lending_open",
            "text": { "en": "{title} until {due}" },
            "values": {
                "title": { "path": "short_title", "else": "title", "as": "text" },
                "due": { "path": "due", "as": "text" }
            }
        },
        {
            "text": { "en": "{penalty} for {holder}" },
            "values": {
                "penalty": {
                    "path": "penalty",
                    "as": "group",
                    "text": { "en": "{since}: {amount}" },
                    "values": {
                        "since": { "path": "penalty.since", "as": "text" },
                        "amount": { "path": "penalty.amount", "as": "text" }
                    }
                },
                "holder": { "path": "reader.name", "as": "text" }
            }
        }
    ])
}

/// Makes the question type answer about loans, refused when what is owed is over the optional input
/// `most`.
fn answer_about_loans_within_a_limit(catalog: &mut Value) {
    catalog["kinds"]["amount"] = json!({ "is": "decimal", "hint": { "en": "An amount" } });
    append_query_input(catalog, "most", "amount");
    catalog["types"][0]["answer"] = answer_about_loans();
    catalog["types"][0]["refusals"] = json!([{
        "over": { "path": "balance_due", "input": "most" },
        "answer": [{
            "text": { "en": "You owe {owed}" },
            "values": { "owed": { "path": "balance_text", "as": "text" } }
        }]
    }]);
}

#[test]
fn fields_of_a_sample_type() {
    assert_eq!(
        fields_after(answer_about_loans_within_a_limit),
        Ok(fields(&[
            "reader.name",
            "count",
            "loans[].short_title",
            "loans[].title",
            "loans[].due",
            "penalty",
            "penalty.since",
            "penalty.amount",
        ]))
    );
}

#[test]
fn fields_of_rows_without_names() {
    assert_eq!(
        [("hours", "."), (".", "."), (".", "title")].map(|(rows, path)| {
            fields_after(|catalog| {
                catalog["types"][0]["answer"] = json!([{
                    "rows": rows,
                    "text": { "en": "{entry}" },
                    "values": { "entry": { "path": path, "as": "text" } }
                }]);
            })
        }),
        [["hours"], ["[]"], ["[].title"]].map(|paths| Ok(fields(&paths)))
    );
}

#[test]
fn fields_in_the_order_of_the_first_language() {
    let listed = fields_after(|catalog| {
        declare_languages(catalog, &["pt-BR", "en"]);
        catalog["types"][0]["answer"] = json!([{
            "text": { "pt-BR": "{title} {date}", "en": "{date} {title}" },
            "values": {
                "title": { "path": "work.title", "as": "text" },
                "date": { "path": "due_on", "as": "text" }
            }
        }]);
    });

    assert_eq!(listed, Ok(fields(&["work.title", "due_on"])));
}
