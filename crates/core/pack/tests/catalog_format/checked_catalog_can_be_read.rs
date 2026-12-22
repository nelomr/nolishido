// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A checked catalog can be read": its languages, its scopes and its question types with their
//! inputs are read as they were written, in the order of the catalog. What is read is compared as JSON.

use nolishido_pack::{Catalog, QuestionType, Scope, TypeInput, parse_catalog};
use serde_json::{Map, Value, json};

use crate::reading_aids_of_an_input::take_card_and_fine_with_aids;
use crate::sample_previews::sample_catalog_with;

/// As `take_card_and_fine_with_aids`, with two scopes, one of them of the loans, and up to 5 first days for
/// the events.
fn take_aids_scopes_and_a_list(catalog: &mut Value) {
    take_card_and_fine_with_aids(catalog);
    catalog["scopes"] = json!([
        { "id": "west", "title": { "en": "West" }, "keywords": { "en": ["west side", "west"] } },
        { "id": "east", "title": { "en": "East" }, "keywords": { "en": ["east"] } }
    ]);
    catalog["types"][0]["scope"] = json!("west");
    catalog["types"][1]["inputs"][0]["max_items"] = json!(5);
}

fn read_catalog(catalog: &Catalog) -> Value {
    json!({
        "languages": catalog.languages().collect::<Vec<_>>(),
        "scopes": catalog.scopes().map(read_scope).collect::<Vec<_>>(),
        "types": catalog
            .question_types()
            .map(|question_type| read_type(catalog, question_type))
            .collect::<Vec<_>>(),
    })
}

fn read_scope(scope: &Scope) -> Value {
    json!({ "id": scope.id(), "keywords": read_words(scope.keywords()) })
}

fn read_type(catalog: &Catalog, question_type: &QuestionType) -> Value {
    json!({
        "id": question_type.id(),
        "scope": question_type.scope(),
        "keywords": read_words(question_type.keywords()),
        "listed_only": question_type.is_listed_only(),
        "inputs": question_type
            .inputs()
            .map(|input| read_input(catalog, input))
            .collect::<Vec<_>>(),
    })
}

fn read_input(catalog: &Catalog, input: &TypeInput) -> Value {
    json!({
        "name": input.name(),
        "kind": input.kind(),
        "max_items": input.max_items(),
        "required": input.is_required(),
        "marks": read_words(input.marks()),
        "only_marked": input.is_only_marked(),
        "not_beside": read_words(input.not_beside()),
        "value_names": catalog.value_names(input).collect::<Vec<_>>(),
    })
}

/// The words of each language, by its tag.
fn read_words<'a>(words: impl Iterator<Item = (&'a str, &'a [String])>) -> Value {
    words
        .map(|(language, words)| (language.to_owned(), json!(words)))
        .collect::<Map<_, _>>()
        .into()
}

/// What is read of an input written with the members `given` and none of the optional ones.
fn input_with(given: Value) -> Value {
    let mut input = json!({
        "max_items": null, "marks": {}, "only_marked": false, "not_beside": {}, "value_names": []
    });
    if let (Value::Object(input), Value::Object(given)) = (&mut input, given) {
        input.extend(given);
    }
    input
}

/// What is read of the inputs of the loans.
fn inputs_of_the_loans() -> [Value; 4] {
    [
        json!({
            "name": "branch", "kind": "branch", "required": true, "value_names": ["Main Desk"]
        }),
        json!({ "name": "most", "kind": "amount", "required": false }),
        json!({
            "name": "card", "kind": "card", "required": false,
            "marks": { "en": ["card"] }, "only_marked": true
        }),
        json!({
            "name": "fine", "kind": "amount", "required": false, "not_beside": { "en": ["cents"] }
        }),
    ]
    .map(input_with)
}

#[test]
fn what_was_written_is_what_is_read() {
    let written =
        sample_catalog_with(take_aids_scopes_and_a_list).expect("the sample catalog is JSON");
    let catalog = parse_catalog(written.as_bytes()).expect("the catalog is accepted");

    let first_day =
        input_with(json!({ "name": "from", "kind": "date", "required": false, "max_items": 5 }));
    let copy = input_with(json!({ "name": "copy", "kind": "copy", "required": true }));
    assert_eq!(
        read_catalog(&catalog),
        json!({
            "languages": ["en"],
            "scopes": [
                { "id": "west", "keywords": { "en": ["west side", "west"] } },
                { "id": "east", "keywords": { "en": ["east"] } }
            ],
            "types": [
                {
                    "id": "branch-loans", "scope": "west", "keywords": { "en": ["loans"] },
                    "listed_only": false, "inputs": inputs_of_the_loans()
                },
                {
                    "id": "branch-events", "scope": null, "keywords": { "en": ["events"] },
                    "listed_only": false, "inputs": [first_day]
                },
                {
                    "id": "copy-status", "scope": null, "keywords": { "en": ["copy"] },
                    "listed_only": false, "inputs": [copy]
                },
                {
                    "id": "room-booking", "scope": null, "keywords": { "en": ["study room"] },
                    "listed_only": true, "inputs": []
                }
            ]
        })
    );
}
