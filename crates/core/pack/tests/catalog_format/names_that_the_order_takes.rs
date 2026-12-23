// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Names that the order takes": the names of `by_order` are in the order of the inputs, and none
//! is of an input that the order never fills.

use serde_json::{Value, json};

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::{append_query_input, minimal_catalog_with};
use crate::what_an_amount_counts::{add_kinds_of_sections_and_amounts, count};
use crate::{refusal, refused};

/// Makes the minimal catalog one of schema 2, whose question type has the optional inputs `item`, `shelf`,
/// `card`, which takes a value only after its mark, `copies`, which counts `item`, and `desks`, which takes a
/// list, of one at most, with `names` as its `by_order`.
fn take_names(catalog: &mut Value, names: &[&str]) {
    catalog["catalog_schema"] = json!(2);
    add_kinds_of_sections_and_amounts(catalog);
    take_only_query_inputs(
        catalog,
        &[
            ("item", "section"),
            ("shelf", "section"),
            ("card", "section"),
            ("copies", "copies"),
            ("desks", "section"),
        ],
    );
    catalog["types"][0]["inputs"][2]["marks"] = json!({ "en": ["card"] });
    catalog["types"][0]["inputs"][2]["only_marked"] = json!(true);
    count(catalog, 3, "item");
    catalog["types"][0]["inputs"][4]["max_items"] = json!(1);
    catalog["types"][0]["by_order"] = json!(names);
}

#[test]
fn names_that_break_a_rule() {
    let first_name = refused("Catalog.Input", "/types/0/by_order/0");
    let second_name = refused("Catalog.Input", "/types/0/by_order/1");
    for (names, expected) in [
        (["item", "shelf"].as_slice(), None),
        (["shelf", "item"].as_slice(), Some(&second_name)),
        (["item", "card"].as_slice(), Some(&second_name)),
        (["item", "copies"].as_slice(), Some(&second_name)),
        (["item", "desks"].as_slice(), Some(&second_name)),
        (["item", "copies", "shelf"].as_slice(), Some(&second_name)),
        (["card", "copies"].as_slice(), Some(&first_name)),
    ] {
        let catalog = minimal_catalog_with(|catalog| take_names(catalog, names))
            .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog).as_ref(), expected, "{names:?}");
    }
}

#[test]
fn names_that_leave_inputs_out_are_accepted() {
    // The last one has a mark, but the order can fill it too.
    let catalog = minimal_catalog_with(|catalog| {
        take_names(catalog, &["item", "shelf", "other"]);
        append_query_input(catalog, "other", "section");
        catalog["types"][0]["inputs"][5]["marks"] = json!({ "en": ["other"] });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}
