// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Inputs that the order fills": a question type lists two or more of its inputs, each once,
//! whose values the order tells apart.

use serde_json::{Value, json};

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::minimal_catalog_with;
use crate::{refusal, refused};

/// The place of the list.
const LIST: &str = "/types/0/by_order";

/// The minimal catalog in schema 2, whose question type has the inputs `first` and `second` and `names` as
/// its `by_order`.
fn catalog_with_order(names: &Value) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        take_only_query_inputs(catalog, &[("first", "branch"), ("second", "branch")]);
        catalog["types"][0]["by_order"] = names.clone();
    })
}

#[test]
fn names_of_the_list() {
    let second_entry = format!("{LIST}/1");
    for (case, names, expected) in [
        ("two inputs", json!(["first", "second"]), None),
        (
            "an input that does not exist",
            json!(["first", "third"]),
            Some(refused("Catalog.Reference", &second_entry)),
        ),
        (
            "an input twice",
            json!(["first", "first"]),
            Some(refused("Catalog.Id", &second_entry)),
        ),
        (
            "one input",
            json!(["first"]),
            Some(refused("Catalog.Shape", LIST)),
        ),
        ("no input", json!([]), Some(refused("Catalog.Shape", LIST))),
        (
            "1,001 entries",
            json!(vec!["first"; 1_001]),
            Some(refused("Catalog.Limit", LIST)),
        ),
    ] {
        let catalog = catalog_with_order(&names).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}
