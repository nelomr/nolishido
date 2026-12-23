// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Values that a plan shows".

use serde_json::json;

use crate::built_engine::sample_engine;
use crate::sample_pack::{BOOK_SEARCH, sample_pack, sample_pack_with};
use crate::shown_plan::{plan, shown_left_out, shown_values};

#[test]
fn values_as_given_and_as_sent() {
    let pack = sample_pack().expect("the sample pack loads");

    let plan = plan(
        &sample_engine(),
        &pack,
        "branch-loans",
        &[("most", "5.00"), ("branch", "main desk")],
    );

    assert_eq!(
        plan.as_ref().map(shown_values),
        Ok(vec![
            (
                "branch",
                "The branch to look up",
                "main desk",
                Some("central"),
                Some("Main Desk")
            ),
            ("most", "The highest balance to accept", "5.00", None, None),
        ])
    );
}

#[test]
fn value_that_was_given_as_its_code() {
    let pack = sample_pack().expect("the sample pack loads");

    let plan = plan(
        &sample_engine(),
        &pack,
        "branch-loans",
        &[("branch", "central")],
    );

    assert_eq!(
        plan.as_ref().map(shown_values),
        Ok(vec![(
            "branch",
            "The branch to look up",
            "central",
            Some("central"),
            Some("Main Desk")
        )])
    );
}

#[test]
fn name_of_a_list() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let plans = ["0306406152", "0306406152, 0198526636"]
        .map(|books| plan(&engine, &pack, "book-search", &[("books", books)]));

    assert_eq!(
        plans.each_ref().map(|plan| plan.as_ref().map(shown_values)),
        [
            Ok(vec![(
                "books",
                "The books to find",
                "0306406152",
                Some("0306406152"),
                Some("First Folio")
            )]),
            Ok(vec![(
                "books",
                "The books to find",
                "0306406152, 0198526636",
                Some("0306406152,0198526636"),
                None
            )]),
        ]
    );
}

#[test]
fn list_whose_text_is_also_the_one_of_a_name() {
    let pack = sample_pack_with(|manifest| {
        let catalog = &mut manifest["catalog"];
        catalog["kinds"]["volume"] = json!({
            "is": "pattern",
            "pattern": "[0-9,]+",
            "aliases": { "Both": "1,2" },
            "hint": { "en": "A volume, or two of them" },
        });
        catalog["types"][BOOK_SEARCH]["inputs"][2]["kind"] = json!("volume");
    })
    .expect("the pack whose `books` takes volumes loads");

    let plan = plan(&sample_engine(), &pack, "book-search", &[("books", "1, 2")]);

    assert_eq!(
        plan.as_ref().map(shown_values),
        Ok(vec![(
            "books",
            "The books to find",
            "1, 2",
            Some("1,2"),
            None
        )]),
        "`Both` stands for one value, and two were given"
    );
}

#[test]
fn values_given_and_left_out_are_in_the_order_of_the_type() {
    let pack = sample_pack().expect("the sample pack loads");

    // The type lists `note`, `most`, `books` and `book`.
    let plan = plan(
        &sample_engine(),
        &pack,
        "book-search",
        &[("book", "0306406152"), ("note", "by the door")],
    );

    let names = plan.as_ref().map(|plan| {
        let given: Vec<_> = shown_values(plan)
            .into_iter()
            .map(|value| value.0)
            .collect();
        let left_out: Vec<_> = shown_left_out(plan)
            .into_iter()
            .map(|input| input.0)
            .collect();
        (given, left_out)
    });
    assert_eq!(names, Ok((vec!["note", "book"], vec!["most", "books"])));
}
