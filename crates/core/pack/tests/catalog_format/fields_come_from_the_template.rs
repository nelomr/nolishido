// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Fields come from the template": the fields of a question type are the paths the values of
//! its answer read, each once, in the order of their placeholders in the first declared language.

use nolishido_pack::answer_fields;
use serde_json::{Value, json};

use crate::minimal_catalog::declare_languages;
use crate::rendered_answers::catalog_with;
use crate::sample_previews::{sample_catalog, sample_previews};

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

#[test]
fn fields_of_a_sample_type() {
    let catalog = sample_catalog().expect("the sample catalog is accepted");
    let cases = sample_previews().expect("the previews are read").answers;

    let listed: Vec<_> = cases
        .iter()
        .map(|case| {
            let fields = answer_fields(&catalog, &case.type_id).map_err(|error| error.code());
            (&case.type_id, fields)
        })
        .collect();
    let expected: Vec<_> = cases
        .iter()
        .map(|case| (&case.type_id, Ok(case.fields.clone())))
        .collect();

    assert_eq!(listed, expected);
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
