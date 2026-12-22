// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Request of a route": a request is the route of its type with the values of its inputs in
//! their places, and only an answered type has one.

use serde_json::{Value, json};

use crate::built_requests::{
    append_unsent_limit, request_of, request_of_type, take_only_query_inputs,
};
use crate::minimal_catalog::{append, append_query_input};
use crate::rendered_answers::{catalog_with, refusal_of_answer};

/// Makes the question type take two inputs in the path, two in the query and one that is not sent, the
/// sent ones under other names.
fn take_path_query_and_unsent_inputs(catalog: &mut Value) {
    catalog["kinds"]["floor"] =
        json!({ "is": "integer", "min": 1, "max": 9, "hint": { "en": "A floor" } });
    catalog["kinds"]["rows"] = json!({
        "is": "integer", "min": 1, "max": 9, "hint": { "en": "A number of rows" }
    });
    catalog["kinds"]["day"] = json!({
        "is": "choice", "values": ["monday"], "hint": { "en": "A day of the week" }
    });
    let mut branch = catalog["types"][0]["inputs"][0].clone();
    branch["send"]["name"] = json!("place");
    let mut floor = branch.clone();
    floor["name"] = json!("floor");
    floor["kind"] = json!("floor");
    floor["send"]["name"] = json!("level");
    catalog["types"][0]["inputs"] = json!([floor, branch]);
    catalog["types"][0]["routes"] = json!(["/v1/branches/{place}/floors/{level}"]);
    append_query_input(catalog, "limit", "rows");
    append_query_input(catalog, "day", "day");
    catalog["types"][0]["inputs"][2]["send"]["name"] = json!("n");
    catalog["types"][0]["inputs"][3]["send"]["name"] = json!("d");
    append_unsent_limit(catalog);
}

#[test]
fn path_query_and_unsent_inputs() {
    let catalog = catalog_with(take_path_query_and_unsent_inputs).expect("the catalog is accepted");
    let one_name_twice = catalog_with(|catalog| {
        let branch = catalog["types"][0]["inputs"][0].clone();
        catalog["types"][0]["inputs"] = json!([]);
        append_query_input(catalog, "near", "branch");
        catalog["types"][0]["inputs"][0]["send"]["name"] = json!("branch");
        append(&mut catalog["types"][0]["inputs"], branch);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(
                &catalog,
                &[
                    ("branch", "central"),
                    ("floor", "2"),
                    ("day", "monday"),
                    ("most", "3")
                ]
            ),
            request_of(
                &catalog,
                &[
                    ("branch", "central"),
                    ("floor", "2"),
                    ("day", "monday"),
                    ("limit", "5")
                ]
            ),
            request_of(&catalog, &[("branch", "central"), ("floor", "2")]),
            request_of(&one_name_twice, &[("near", "north"), ("branch", "central")]),
        ],
        [
            Ok("/v1/branches/central/floors/2?d=monday".to_owned()),
            Ok("/v1/branches/central/floors/2?n=5&d=monday".to_owned()),
            Ok("/v1/branches/central/floors/2".to_owned()),
            Ok("/v1/branches/central?branch=north".to_owned()),
        ]
    );
}

#[test]
fn listed_only_type_has_no_request() {
    let catalog = catalog_with(|catalog| {
        take_only_query_inputs(catalog, &[]);
        catalog["types"][0]["listed_only"] = json!(true);
        if let Value::Object(members) = &mut catalog["types"][0] {
            members.remove("answer");
        }
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&catalog, &[("branch", "central")]).err(),
            refusal_of_answer(&catalog, "branch-hours", &[("branch", "central")], "{}"),
        ],
        [
            Some(("Preview.ListedOnly", None)),
            Some(("Preview.ListedOnly", None)),
        ]
    );
}

#[test]
fn unknown_type_has_no_request() {
    let catalog = catalog_with(|_| {}).expect("the catalog is accepted");

    assert_eq!(
        [
            request_of_type(&catalog, "branch-events", &[("branch", "central")]).err(),
            refusal_of_answer(&catalog, "branch-events", &[("branch", "central")], "{}"),
        ],
        [
            Some(("Preview.UnknownType", None)),
            Some(("Preview.UnknownType", None)),
        ]
    );
}
