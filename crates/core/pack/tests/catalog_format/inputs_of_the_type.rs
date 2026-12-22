// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Inputs of the type": only the inputs a type declares can be given, every required one
//! is, and the first fault in the order of the type is the refusal.

use serde_json::json;

use crate::built_requests::{append_unsent_limit, request_of, take_only_query_inputs, wrong_value};
use crate::rendered_answers::{catalog_with, refusal_of_answer};

#[test]
fn missing_and_unknown_inputs_are_refused() {
    let one_required = catalog_with(|_| {}).expect("the catalog is accepted");
    let limited = catalog_with(append_unsent_limit).expect("the catalog is accepted");
    let limit_required = catalog_with(|catalog| {
        append_unsent_limit(catalog);
        catalog["types"][0]["inputs"][1]["required"] = json!(true);
    })
    .expect("the catalog is accepted");
    let over_the_limit = r#"{ "fine": 12 }"#;
    let unreadable = r#"{ "fine": 12"#;

    let only_the_branch = [("branch", "central")];
    let answer_refusal = |catalog, inputs: &[(&str, &str)], response| {
        refusal_of_answer(catalog, "branch-hours", inputs, response)
    };

    assert_eq!(
        [
            request_of(&one_required, &[]).err(),
            request_of(&one_required, &[("branch", "central"), ("room", "attic")]).err(),
            request_of(&one_required, &[("Branch", "central")]).err(),
            answer_refusal(&limited, &[("Most", "10")], over_the_limit),
            answer_refusal(&limited, &[("Most", "10")], unreadable),
            request_of(&limit_required, &only_the_branch).err(),
            answer_refusal(&limit_required, &only_the_branch, over_the_limit),
            answer_refusal(&limit_required, &only_the_branch, unreadable),
        ],
        [
            Some(("Input.Missing", Some("branch".to_owned()))),
            Some(("Input.Unknown", None)),
            Some(("Input.Unknown", None)),
            Some(("Input.Unknown", None)),
            Some(("Input.Unknown", None)),
            Some(("Input.Missing", Some("most".to_owned()))),
            Some(("Input.Missing", Some("most".to_owned()))),
            Some(("Input.Missing", Some("most".to_owned()))),
        ]
    );
}

#[test]
fn first_fault_in_the_order_of_the_type() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["floor"] =
            json!({ "is": "integer", "min": 1, "max": 9, "hint": { "en": "A floor" } });
        take_only_query_inputs(catalog, &[("floor", "floor"), ("branch", "branch")]);
        catalog["types"][0]["inputs"][0]["required"] = json!(true);
        catalog["types"][0]["inputs"][1]["required"] = json!(true);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&catalog, &[("branch", "nowhere")]),
            request_of(&catalog, &[("floor", "x")]),
            request_of(
                &catalog,
                &[("floor", "x"), ("branch", "nowhere"), ("room", "attic")]
            ),
        ],
        [
            Err(("Input.Missing", Some("floor".to_owned()))),
            Err(wrong_value("floor")),
            Err(("Input.Unknown", None)),
        ]
    );
}
