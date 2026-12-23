// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Required amount": a required input counts only a required one.

use serde_json::json;

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::minimal_catalog_with;
use crate::what_an_amount_counts::{add_kinds_of_sections_and_amounts, count};
use crate::{refusal, refused};

/// The minimal catalog in schema 2, whose question type has the inputs `item`, which takes `LAW`, and
/// `copies`, which takes numbers and counts `item`, each required or not.
fn catalog_with_copies(
    is_item_required: bool,
    are_copies_required: bool,
) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        add_kinds_of_sections_and_amounts(catalog);
        take_only_query_inputs(catalog, &[("item", "section"), ("copies", "copies")]);
        count(catalog, 1, "item");
        let inputs = &mut catalog["types"][0]["inputs"];
        inputs[0]["required"] = json!(is_item_required);
        inputs[1]["required"] = json!(are_copies_required);
    })
}

#[test]
fn amount_and_what_it_counts_required_or_not() {
    let refused_at_counts = refused("Catalog.Input", "/types/0/inputs/1/counts");
    for (case, is_item_required, are_copies_required, expected) in [
        ("both", true, true, None),
        ("neither", false, false, None),
        ("the item alone", true, false, None),
        ("the copies alone", false, true, Some(refused_at_counts)),
    ] {
        let catalog = catalog_with_copies(is_item_required, are_copies_required)
            .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "required: {case}");
    }
}
