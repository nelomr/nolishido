// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Form of a value": a piece of a value is missing, a number or a text, by what was read and
//! never by what it printed.

use nolishido_pack::ValueForm::{self, Missing, Number, Text};
use serde_json::{Map, Value, json};

use crate::rendered_answers::catalog_with;
use crate::seen_piece::values_in;

/// The text and the form of the value of each of `values`, each a value of a block and the member it reads,
/// under the path `v0`, `v1` and so on.
fn texts_and_forms(values: &[(Value, Value)]) -> Result<Vec<(String, ValueForm)>, String> {
    let names: Vec<String> = (0..values.len()).map(|index| format!("v{index}")).collect();
    let members = |given: fn(&(Value, Value)) -> &Value| -> Map<String, Value> {
        names
            .iter()
            .cloned()
            .zip(values.iter().map(|value| given(value).clone()))
            .collect()
    };
    let text = format!("{{{}}}", names.join("} {"));
    let mut printed = members(|(format, _)| format);
    for (name, value) in &mut printed {
        value["path"] = json!(name);
    }
    let catalog = catalog_with(|catalog| {
        catalog["words"]["days"] = json!({ "en": " days" });
        catalog["words"]["unlimited"] = json!({ "en": "no limit" });
        catalog["types"][0]["answer"] = json!([{ "text": { "en": text }, "values": printed }]);
    })
    .map_err(|error| error.to_string())?;
    let response = Value::Object(members(|(_, received)| received)).to_string();
    values_in(&catalog, "en", &response)
        .map(|values| {
            values
                .into_iter()
                .map(|value| (value.text, value.form))
                .collect()
        })
        .map_err(str::to_owned)
}

/// The texts and the forms that a scenario expects.
fn expected(values: &[(&str, ValueForm)]) -> Vec<(String, ValueForm)> {
    values
        .iter()
        .map(|(text, form)| ((*text).to_owned(), *form))
        .collect()
}

#[test]
fn forms_of_the_values_of_an_answer() {
    let text = json!({ "as": "text" });
    let group = json!({
        "as": "group", "text": { "en": "{only}" },
        "values": { "only": { "path": "v7", "as": "text" } }
    });

    assert_eq!(
        texts_and_forms(&[
            (text.clone(), json!(12)),
            (json!({ "as": "text", "unit": "days" }), json!("0.50")),
            (text.clone(), json!("-3")),
            (text.clone(), json!("1e3")),
            (text.clone(), json!("2030-01-15")),
            (json!({ "as": "flag" }), json!(true)),
            (json!({ "as": "list" }), json!([1])),
            (group, json!(5)),
            (text, json!(null)),
            (json!({ "as": "text", "null": "unlimited" }), json!(null)),
        ]),
        Ok(expected(&[
            ("12", Number),
            ("0.50 days", Number),
            ("-3", Number),
            ("1e3", Text),
            ("2030-01-15", Text),
            ("yes", Text),
            ("1", Text),
            ("5", Text),
            ("not available", Missing),
            ("no limit", Missing),
        ]))
    );
}

#[test]
fn form_is_that_of_what_was_read() {
    assert_eq!(
        texts_and_forms(&[
            (json!({ "as": "text" }), json!("not available")),
            (json!({ "as": "text" }), json!(1e3)),
            (json!({ "as": "words" }), json!("12")),
            (json!({ "as": "flag" }), json!("yes")),
            (json!({ "as": "list" }), json!([null])),
            (json!({ "as": "text", "else": "v1" }), json!([])),
        ]),
        Ok(expected(&[
            ("not available", Text),
            ("1000", Number),
            ("12", Text),
            ("not available", Missing),
            ("not available", Text),
            ("1000", Number),
        ]))
    );
}
