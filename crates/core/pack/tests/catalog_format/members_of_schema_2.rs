// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Members of schema 2 in schema 1": what an amount counts and the inputs that the order
//! fills are refused in schema 1, and both are read from a checked catalog of schema 2 or 3 as they were
//! written, as is what is taken when an input is left out.

use nolishido_pack::{Catalog, QuestionType, TypeInput, parse_catalog};
use serde_json::{Value, json};

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::{MINIMAL_CATALOG, append, declare_languages, minimal_catalog_with};
use crate::what_an_amount_counts::{add_kinds_of_sections_and_amounts, count};
use crate::{refusal, refused};

/// Gives the question type the optional inputs `item`, `shelf`, `copies` and `limit`; the last two take
/// numbers.
fn take_four_inputs(catalog: &mut Value) {
    add_kinds_of_sections_and_amounts(catalog);
    take_only_query_inputs(
        catalog,
        &[
            ("item", "section"),
            ("shelf", "section"),
            ("copies", "copies"),
            ("limit", "amount"),
        ],
    );
}

/// Gives `copies`, the third input of the question type, what it counts.
fn say_what_copies_count(catalog: &mut Value) {
    count(catalog, 2, "item");
}

/// Gives the question type the inputs that the order fills.
fn say_what_the_order_fills(catalog: &mut Value) {
    catalog["types"][0]["by_order"] = json!(["item", "shelf"]);
}

/// Makes the minimal catalog one of `schema` in English and French, with a question type that has the three
/// members and another that has none.
fn take_the_three_members(catalog: &mut Value, schema: u64) {
    catalog["catalog_schema"] = json!(schema);
    take_four_inputs(catalog);
    declare_languages(catalog, &["en", "fr"]);
    let mut other_type = catalog["types"][0].clone();
    other_type["id"] = json!("branch-address");
    append(&mut catalog["types"], other_type);
    say_what_copies_count(catalog);
    say_what_the_order_fills(catalog);
    catalog["types"][0]["inputs"][3]["when_left_out"] =
        json!({ "en": "Every copy", "fr": "Tous les exemplaires" });
}

/// The three members of each question type of `catalog`, as they are read.
fn read_members(catalog: &Catalog) -> Value {
    catalog.question_types().map(read_members_of).collect()
}

fn read_members_of(question_type: &QuestionType) -> Value {
    json!({
        "by_order": question_type.by_order(),
        "counts": question_type.inputs().map(TypeInput::counts).collect::<Vec<_>>(),
        "when_left_out": question_type
            .inputs()
            .map(|input| ["en", "fr"].map(|language| input.when_left_out(language)))
            .collect::<Vec<_>>(),
    })
}

/// The minimal catalog in schema 1 with the inputs of an amount, changed by `edit`.
fn catalog_of_schema_1(edit: fn(&mut Value)) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        take_four_inputs(catalog);
        edit(catalog);
    })
}

#[test]
fn each_member_in_each_schema() {
    for schema in [2, 3] {
        let with_the_three =
            minimal_catalog_with(|catalog| take_the_three_members(catalog, schema))
                .expect("the minimal catalog is JSON");
        let read = parse_catalog(with_the_three.as_bytes())
            .map(|catalog| read_members(&catalog))
            .map_err(|error| (error.code(), error.at()));

        assert_eq!(
            read,
            Ok(json!([
                {
                    "by_order": ["item", "shelf"],
                    "counts": [null, null, "item", null],
                    "when_left_out": [
                        [null, null], [null, null], [null, null], ["Every copy", "Tous les exemplaires"]
                    ]
                },
                {
                    "by_order": [],
                    "counts": [null, null, null, null],
                    "when_left_out": [[null, null], [null, null], [null, null], [null, null]]
                }
            ])),
            "schema {schema}"
        );
    }
    for (catalog, place) in [
        (
            catalog_of_schema_1(say_what_copies_count),
            "/types/0/inputs/2/counts",
        ),
        (
            catalog_of_schema_1(say_what_the_order_fills),
            "/types/0/by_order",
        ),
    ] {
        let catalog = catalog.expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{place}"
        );
    }
}

#[test]
fn member_of_schema_2_given_as_null_is_refused() {
    let schema_2 = MINIMAL_CATALOG.replace(r#""catalog_schema": 1"#, r#""catalog_schema": 2"#);
    for (member, before, place) in [
        (
            r#""counts": null"#,
            r#""kind": "branch","#,
            "line 41, column 14",
        ),
        (
            r#""by_order": null"#,
            r#""topic": "hours","#,
            "line 33, column 16",
        ),
    ] {
        let catalog = schema_2.replace(before, &format!("{before}\n{member},"));

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{member}"
        );
    }
}
