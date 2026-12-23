// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Checks of values by kind".

use serde_json::json;

use crate::built_engine::{AskedTexts, engine_that_records_its_checks, sample_engine};
use crate::sample_pack::{sample_pack, sample_pack_with};
use crate::shown_plan::{refused_for, verdict};

#[test]
fn right_shape_that_is_not_genuine() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let verdicts = ["0306406152", "0306406153"]
        .map(|book| verdict(&engine, &pack, "book-search", &[("book", book)]));

    assert_eq!(
        verdicts,
        [Ok(()), refused_for("Input.NotGenuine", "book")],
        "the last digit of the second is wrong"
    );
}

#[test]
fn name_and_list_are_judged_by_the_text_they_stand_for() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let verdicts = [
        ("book", "first folio"),
        ("books", "0306406152, 0306406153"),
        ("most", "13"),
    ]
    .map(|given| verdict(&engine, &pack, "book-search", &[given]));

    assert_eq!(
        verdicts,
        [
            Ok(()),
            refused_for("Input.NotGenuine", "books"),
            refused_for("Input.NotGenuine", "most"),
        ]
    );
}

#[test]
fn check_is_given_one_value_whole_and_a_list_item_by_item() {
    let pack = sample_pack().expect("the sample pack loads");
    let asked = AskedTexts::default();

    let verdict = verdict(
        &engine_that_records_its_checks(&asked),
        &pack,
        "book-search",
        &[("note", "one, two"), ("books", "0140449132 , First Folio")],
    );

    assert_eq!(
        (verdict, asked.list()),
        (
            Ok(()),
            ["note one, two", "isbn 0140449132", "isbn 0306406152"]
                .map(str::to_owned)
                .to_vec()
        ),
        "the kinds and the texts that the check was asked about"
    );
}

#[test]
fn check_of_a_module_that_the_pack_does_not_require() {
    let pack = sample_pack_with(|manifest| manifest["required_modules"] = json!([]))
        .expect("the pack that requires no module loads");
    let asked = AskedTexts::default();

    let verdict = verdict(
        &engine_that_records_its_checks(&asked),
        &pack,
        "book-search",
        &[("book", "0306406153")],
    );

    assert_eq!(
        (verdict, asked.list()),
        (Ok(()), vec![]),
        "nothing was asked of the check"
    );
}

#[test]
fn refusals_before_the_checks() {
    let pack = sample_pack().expect("the sample pack loads");
    let asked = AskedTexts::default();

    let verdict = verdict(
        &engine_that_records_its_checks(&asked),
        &pack,
        "book-search",
        &[("book", "030640615")],
    );

    assert_eq!(
        (verdict, asked.list()),
        (refused_for("Input.Value", "book"), vec![]),
        "nothing was asked of the check"
    );
}
