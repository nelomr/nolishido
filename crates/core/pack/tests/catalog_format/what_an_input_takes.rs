// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What an input takes can be asked": the text an input would send for a value, beside the
//! request that sends it, and whether an input takes numbers. Requirement "Whether an input takes a choice can
//! be asked".

use nolishido_pack::{Catalog, QuestionType, TypeInput};
use serde_json::{Value, json};

use crate::built_requests::{Refusal, request_of, take_only_query_inputs, wrong_value};
use crate::rendered_answers::catalog_with;

/// The inputs of every question type of `catalog`.
fn inputs_of(catalog: &Catalog) -> impl Iterator<Item = &TypeInput> {
    catalog.question_types().flat_map(QuestionType::inputs)
}

/// The text that the input `name` would send for `value`, and the request for that value alone.
fn text_and_request(
    catalog: &Catalog,
    (name, value): (&str, &str),
) -> (Option<String>, Result<String, Refusal>) {
    let text = inputs_of(catalog)
        .find(|input| input.name() == name)
        .and_then(|input| catalog.value_text(input, value));
    (text, request_of(catalog, &[(name, value)]))
}

/// The names of the inputs that take numbers.
fn names_that_take_numbers(catalog: &Catalog) -> Vec<&str> {
    inputs_of(catalog)
        .filter(|input| catalog.takes_numbers(input))
        .map(TypeInput::name)
        .collect()
}

/// A kind of pattern, with `example` when it has one.
fn pattern_kind(pattern: &str, example: Option<&str>) -> Value {
    let mut kind = json!({ "is": "pattern", "pattern": pattern, "hint": { "en": "A code" } });
    if let Some(example) = example {
        kind["example"] = json!(example);
    }
    kind
}

#[test]
fn value_is_judged_as_a_request_judges_it() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["branch"]["values"] = json!(["CENTRAL", "NORTH"]);
        catalog["kinds"]["branch"]["aliases"] = json!({ "central": "CENTRAL" });
        catalog["kinds"]["seats"] = json!({
            "is": "integer", "min": 0, "max": 400, "hint": { "en": "A number of seats" }
        });
        take_only_query_inputs(catalog, &[("near", "branch"), ("seats", "seats")]);
    })
    .expect("the catalog is accepted");

    let central = (
        Some("CENTRAL".to_owned()),
        Ok("/v1/rooms?near=CENTRAL".to_owned()),
    );
    assert_eq!(
        [
            ("near", "Central"),
            ("near", "CENTRAL"),
            ("near", "nowhere"),
            ("seats", "007"),
        ]
        .map(|given| text_and_request(&catalog, given)),
        [
            central.clone(),
            central,
            (None, Err(wrong_value("near"))),
            (Some("7".to_owned()), Ok("/v1/rooms?seats=7".to_owned())),
        ]
    );
}

#[test]
fn list_is_judged_as_a_request_judges_it() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["shelf"] = json!({
            "is": "choice", "values": ["a", "b", "c", "d"], "hint": { "en": "A shelf" }
        });
        take_only_query_inputs(catalog, &[("shelves", "shelf")]);
        catalog["types"][0]["inputs"][0]["max_items"] = json!(3);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        ["a,b", "a,a", "a,b,c,d"].map(|shelves| text_and_request(&catalog, ("shelves", shelves))),
        [
            (
                Some("a,b".to_owned()),
                Ok("/v1/rooms?shelves=a%2Cb".to_owned())
            ),
            (None, Err(wrong_value("shelves"))),
            (None, Err(wrong_value("shelves"))),
        ]
    );
}

#[test]
fn inputs_that_take_numbers() {
    let catalog = catalog_with(|catalog| {
        let kinds = &mut catalog["kinds"];
        kinds["height"] = json!({ "is": "decimal", "hint": { "en": "A height" } });
        kinds["seats"] = json!({
            "is": "integer", "min": 10, "max": 400, "hint": { "en": "A number of seats" }
        });
        kinds["width"] = pattern_kind("[0-9.]+", Some("12.5"));
        kinds["section"] = pattern_kind("[A-Z]{3}", Some("LAW"));
        kinds["note"] = pattern_kind("[0-9]+", None);
        kinds["floor"] = json!({
            "is": "choice", "values": ["1", "2"], "hint": { "en": "A floor" }
        });
        take_only_query_inputs(
            catalog,
            &["height", "seats", "width", "section", "note", "floor"].map(|name| (name, name)),
        );
    })
    .expect("the catalog is accepted");

    assert_eq!(
        names_that_take_numbers(&catalog),
        ["height", "seats", "width"]
    );
}

#[test]
fn example_that_stands_for_a_number_is_one() {
    let catalog = catalog_with(|catalog| {
        let kinds = &mut catalog["kinds"];
        kinds["copies"] = pattern_kind("[0-9]+", Some("dozen"));
        kinds["copies"]["aliases"] = json!({ "Dozen": "12" });
        kinds["section"] = pattern_kind("[A-Z]{3}", Some("legal"));
        kinds["section"]["aliases"] = json!({ "Legal": "LAW" });
        // An example of digits is a number, even when the value it stands for is none.
        kinds["shelf"] = pattern_kind("[A-Z]{3}", Some("12"));
        kinds["shelf"]["aliases"] = json!({ "12": "LAW" });
        take_only_query_inputs(
            catalog,
            &["copies", "section", "shelf"].map(|name| (name, name)),
        );
    })
    .expect("the catalog is accepted");

    assert_eq!(names_that_take_numbers(&catalog), ["copies", "shelf"]);
}

#[test]
fn inputs_that_take_a_choice() {
    let catalog = catalog_with(|catalog| {
        let kinds = &mut catalog["kinds"];
        kinds["branch"]["values"] = json!(["CENTRAL", "NORTH"]);
        kinds["floor"] = json!({
            "is": "choice", "values": ["1", "2"], "hint": { "en": "A floor" }
        });
        // It takes two values, as a choice does, and it is none.
        kinds["section"] = pattern_kind("LAW|ART", Some("LAW"));
        kinds["height"] = json!({ "is": "decimal", "hint": { "en": "A height" } });
        kinds["seats"] = json!({
            "is": "integer", "min": 10, "max": 400, "hint": { "en": "A number of seats" }
        });
        take_only_query_inputs(
            catalog,
            &["branch", "floor", "section", "height", "seats"].map(|name| (name, name)),
        );
    })
    .expect("the catalog is accepted");

    let names_that_take_a_choice: Vec<&str> = inputs_of(&catalog)
        .filter(|input| catalog.takes_a_choice(input))
        .map(TypeInput::name)
        .collect();

    assert_eq!(names_that_take_a_choice, ["branch", "floor"]);
}
