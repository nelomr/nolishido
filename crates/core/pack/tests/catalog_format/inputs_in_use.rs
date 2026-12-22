// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Inputs in use": every input is sent or used by a refusal rule, and each use takes only
//! the inputs it has a meaning for.

use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, append, append_query_input, minimal_catalog_with};
use crate::{refusal, refused};

/// Declares the `pattern` kind `room`, whose values are a floor and a room joined by a dot.
fn declare_room_kind(catalog: &mut Value) {
    catalog["kinds"]["room"] = json!({
        "is": "pattern", "pattern": "[a-z.]+", "hint": { "en": "A floor and a room" }
    });
}

/// Declares the `decimal` kind `distance`.
fn declare_distance_kind(catalog: &mut Value) {
    catalog["kinds"]["distance"] = json!({ "is": "decimal", "hint": { "en": "A distance" } });
}

#[test]
fn optional_path_input_is_refused() {
    let cases: [(&str, Edit); 2] = [
        ("a path input that is not required", |catalog| {
            catalog["types"][0]["inputs"][0]["required"] = json!(false);
        }),
        ("a path input that is a list", |catalog| {
            catalog["types"][0]["inputs"][0]["max_items"] = json!(2);
        }),
    ];

    for (case, edit) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Input", "/types/0/inputs/0")),
            "{case}"
        );
    }
}

#[test]
fn split_where_it_has_no_meaning_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a split on a path input",
            |catalog| {
                declare_room_kind(catalog);
                let input = &mut catalog["types"][0]["inputs"][0];
                input["kind"] = json!("room");
                input["send"]["split"] = json!({ "at": ".", "rest": "rest" });
            },
            "/types/0/inputs/0",
        ),
        (
            "a split on a list",
            |catalog| {
                declare_room_kind(catalog);
                append_query_input(catalog, "rooms", "room");
                let input = &mut catalog["types"][0]["inputs"][1];
                input["max_items"] = json!(2);
                input["send"]["split"] = json!({ "at": ".", "rest": "rest" });
            },
            "/types/0/inputs/1",
        ),
        (
            "a split on an input of a decimal kind",
            |catalog| {
                declare_distance_kind(catalog);
                append_query_input(catalog, "distance", "distance");
                catalog["types"][0]["inputs"][1]["send"]["split"] =
                    json!({ "at": ".", "rest": "rest" });
            },
            "/types/0/inputs/1",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Input", place)),
            "{case}"
        );
    }
}

#[test]
fn unused_input_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        declare_distance_kind(catalog);
        append(
            &mut catalog["types"][0]["inputs"],
            json!({
                "name": "distance", "kind": "distance", "required": false,
                "description": { "en": "The longest distance" }
            }),
        );
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Input", "/types/0/inputs/1"))
    );
}

#[test]
fn rule_over_a_value_that_is_not_a_number_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["refusals"] = json!([{
            "over": { "path": "distance", "input": "branch" },
            "answer": [{ "text": { "en": "The branch is too far" } }]
        }]);
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Input", "/types/0/refusals/0/over/input"))
    );
}

#[test]
fn query_input_is_sent_whole_or_split() {
    let catalog = minimal_catalog_with(|catalog| {
        declare_room_kind(catalog);
        append_query_input(catalog, "nearby", "branch");
        append_query_input(catalog, "floor", "room");
        catalog["types"][0]["inputs"][2]["send"]["split"] = json!({ "at": ".", "rest": "room" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn refusal_rule_compares_one_number() {
    let cases: [(&str, Edit, Option<&str>); 3] = [
        ("a decimal", declare_distance_kind, None),
        (
            "an integer",
            |catalog| {
                catalog["kinds"]["distance"] = json!({
                    "is": "integer", "min": 1, "max": 50, "hint": { "en": "A distance" }
                });
            },
            None,
        ),
        (
            "a list of decimals",
            |catalog| {
                declare_distance_kind(catalog);
                catalog["types"][0]["inputs"][1]["max_items"] = json!(2);
            },
            Some("/types/0/refusals/0/over/input"),
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(|catalog| {
            append_query_input(catalog, "distance", "distance");
            catalog["types"][0]["refusals"] = json!([{
                "over": { "path": "distance", "input": "distance" },
                "answer": [{ "text": { "en": "The branch is too far" } }]
            }]);
            edit(catalog);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            place.map(|place| refused("Catalog.Input", place)),
            "{case}"
        );
    }
}
