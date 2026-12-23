// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What an amount counts": an input that takes numbers names the one whose value it is an
//! amount of, which stands before it, takes no number and no list, and is counted once. The amount is one
//! number, and it changes no request.

use nolishido_pack::parse_catalog;
use serde_json::{Value, json};

use crate::built_requests::{Refusal, request_of, take_only_query_inputs};
use crate::minimal_catalog::{Edit, append_query_input, minimal_catalog_with};
use crate::{refusal, refused};

/// Adds the kinds `section`, which takes `LAW`, and `copies` and `amount`, which take numbers: `copies` by
/// the example of its pattern.
pub fn add_kinds_of_sections_and_amounts(catalog: &mut Value) {
    let kinds = &mut catalog["kinds"];
    kinds["section"] = json!({
        "is": "choice", "values": ["LAW", "ART"], "hint": { "en": "A section of the library" }
    });
    kinds["copies"] = json!({
        "is": "pattern", "pattern": "[0-9]+", "example": "12", "hint": { "en": "A number of copies" }
    });
    kinds["amount"] = json!({ "is": "decimal", "hint": { "en": "An amount" } });
}

/// Gives the question type the optional inputs `item`, which takes `LAW`, and `copies` and `limit`, which
/// take numbers.
fn take_item_copies_and_limit(catalog: &mut Value) {
    add_kinds_of_sections_and_amounts(catalog);
    take_only_query_inputs(
        catalog,
        &[
            ("item", "section"),
            ("copies", "copies"),
            ("limit", "amount"),
        ],
    );
}

/// Makes the input `index` of the question type count the input `counted`.
pub fn count(catalog: &mut Value, index: usize, counted: &str) {
    catalog["types"][0]["inputs"][index]["counts"] = json!(counted);
}

/// The minimal catalog in schema 2 with the three inputs, changed by `edit`.
fn catalog_with_amounts(edit: Edit) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        take_item_copies_and_limit(catalog);
        edit(catalog);
    })
}

/// The requests of `catalog` for some copies, with their item and without it, or the refusal of `catalog`.
fn requests_for_copies(catalog: &str) -> Result<[Result<String, Refusal>; 2], (String, String)> {
    let catalog =
        parse_catalog(catalog.as_bytes()).map_err(|error| (error.code().to_owned(), error.at()))?;
    Ok([
        request_of(&catalog, &[("item", "LAW"), ("copies", "2")]),
        request_of(&catalog, &[("copies", "2")]),
    ])
}

/// Compares the refusal of the catalog of each case with the `code` and the place of its `counts`: the
/// input of that index.
fn compare_refusals(cases: &[(&str, Edit, &str, usize)]) -> Result<(), serde_json::Error> {
    for (case, edit, code, index) in cases {
        let catalog = catalog_with_amounts(*edit)?;

        assert_eq!(
            refusal(&catalog),
            Some(refused(code, &format!("/types/0/inputs/{index}/counts"))),
            "{case}"
        );
    }
    Ok(())
}

#[test]
fn amount_and_what_it_counts() {
    let catalog = catalog_with_amounts(|catalog| count(catalog, 1, "item"))
        .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
    compare_refusals(&[
        (
            "copies of copies",
            |catalog| count(catalog, 1, "copies"),
            "Catalog.Input",
            1,
        ),
        (
            "copies of a later amount",
            |catalog| count(catalog, 1, "limit"),
            "Catalog.Input",
            1,
        ),
        (
            "copies of a list",
            |catalog| {
                catalog["types"][0]["inputs"][0]["max_items"] = json!(3);
                count(catalog, 1, "item");
            },
            "Catalog.Input",
            1,
        ),
        (
            "an item counted twice",
            |catalog| {
                count(catalog, 1, "item");
                count(catalog, 2, "item");
            },
            "Catalog.Input",
            2,
        ),
        (
            "an item of copies",
            |catalog| count(catalog, 0, "copies"),
            "Catalog.Input",
            0,
        ),
        (
            "copies of an input that does not exist",
            |catalog| count(catalog, 1, "shelf"),
            "Catalog.Reference",
            1,
        ),
    ])
    .expect("the minimal catalog is JSON");
}

#[test]
fn each_rule_alone_refuses_what_an_amount_counts() {
    compare_refusals(&[
        (
            "a number that stands before",
            |catalog| count(catalog, 2, "copies"),
            "Catalog.Input",
            2,
        ),
        (
            "no number, but it stands after",
            |catalog| {
                append_query_input(catalog, "other", "section");
                count(catalog, 1, "other");
            },
            "Catalog.Input",
            1,
        ),
        (
            "an input that takes no number and counts",
            |catalog| {
                append_query_input(catalog, "other", "section");
                count(catalog, 3, "item");
            },
            "Catalog.Input",
            3,
        ),
        (
            "an amount that takes a list of one",
            |catalog| {
                catalog["types"][0]["inputs"][1]["max_items"] = json!(1);
                count(catalog, 1, "item");
            },
            "Catalog.Input",
            1,
        ),
        (
            "a counted input that takes a list of one",
            |catalog| {
                catalog["types"][0]["inputs"][0]["max_items"] = json!(1);
                count(catalog, 1, "item");
            },
            "Catalog.Input",
            1,
        ),
    ])
    .expect("the minimal catalog is JSON");
}

#[test]
fn what_an_amount_counts_does_not_change_a_request() {
    let catalogs = [
        catalog_with_amounts(|catalog| count(catalog, 1, "item")),
        catalog_with_amounts(|_| {}),
    ]
    .map(|catalog| catalog.expect("the minimal catalog is JSON"));

    let requests = Ok([
        Ok("/v1/rooms?item=LAW&copies=2".to_owned()),
        Ok("/v1/rooms?copies=2".to_owned()),
    ]);
    assert_eq!(
        catalogs.map(|catalog| requests_for_copies(&catalog)),
        [requests.clone(), requests]
    );
}
