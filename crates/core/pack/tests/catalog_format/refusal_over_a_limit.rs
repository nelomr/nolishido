// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Refusal over a limit": a rule replaces the answer when a member is over the input given,
//! or cannot be compared with it.

use serde_json::{Value, json};

use crate::minimal_catalog::{append, append_query_input};
use crate::rendered_answers::{answer_to_inputs, catalog_with, text_lines};

/// Makes the answer the fine for a late book, refused when it is over the optional input `most`.
fn answer_with_a_limited_fine(catalog: &mut Value) {
    catalog["kinds"]["amount"] = json!({ "is": "decimal", "hint": { "en": "An amount" } });
    append_query_input(catalog, "most", "amount");
    catalog["types"][0]["answer"] = json!([{
        "text": { "en": "Fine: {fine}" },
        "values": { "fine": { "path": "fine", "as": "text" } }
    }]);
    catalog["types"][0]["refusals"] = json!([{
        "over": { "path": "fine", "input": "most" },
        "answer": [{ "text": { "en": "The fine is not within your limit" } }]
    }]);
}

#[test]
fn value_over_equal_and_under_the_limit() {
    let catalog = catalog_with(answer_with_a_limited_fine).expect("the catalog is accepted");

    assert_eq!(
        [
            ("0.3", r#"{ "fine": "0.30000000000000001" }"#),
            ("0.3", r#"{ "fine": 0.30000000000000001 }"#),
            ("0.3", r#"{ "fine": "0.30" }"#),
            ("0.3", r#"{ "fine": 0.29 }"#),
            ("0.3", r#"{ "fine": "-0.5" }"#),
            ("-0", r#"{ "fine": 0 }"#),
            ("9", r#"{ "fine": "10" }"#),
            ("10", r#"{ "fine": 9 }"#),
            ("-2", r#"{ "fine": -1 }"#),
            ("-1", r#"{ "fine": -2 }"#),
            ("10", r#"{ "fine": "008" }"#),
            ("1000", r#"{ "fine": 1e3 }"#),
        ]
        .map(|(most, response)| answer_to_inputs(&catalog, &[("most", most)], response)),
        [
            (true, "The fine is not within your limit"),
            (false, "Fine: 0.3"),
            (false, "Fine: 0.30"),
            (false, "Fine: 0.29"),
            (false, "Fine: -0.5"),
            (false, "Fine: 0"),
            (true, "The fine is not within your limit"),
            (false, "Fine: 9"),
            (true, "The fine is not within your limit"),
            (false, "Fine: -2"),
            (false, "Fine: 008"),
            (false, "Fine: 1000"),
        ]
        .map(|(refused, line)| Ok((refused, text_lines(&[line]))))
    );
}

#[test]
fn value_that_cannot_be_compared_refuses() {
    let catalog = catalog_with(answer_with_a_limited_fine).expect("the catalog is accepted");

    assert_eq!(
        [
            ("0.3", r#"{ "fine": null }"#),
            ("0.3", "{}"),
            ("0.3", r#"{ "fine": "n/a" }"#),
            ("0.3", r#"{ "fine": "1e-3" }"#),
            ("n/a", r#"{ "fine": 0 }"#),
            ("1e3", r#"{ "fine": 0 }"#),
            ("", r#"{ "fine": 0 }"#),
            ("10", r#"{ "fine": true }"#),
            ("10", r#"{ "fine": "+1" }"#),
            ("10", r#"{ "fine": ".5" }"#),
            ("10", r#"{ "fine": "5." }"#),
            ("10", r#"{ "fine": " 1" }"#),
            ("10", r#"{ "fine": "\u0661" }"#),
        ]
        .map(|(most, response)| answer_to_inputs(&catalog, &[("most", most)], response)),
        [(); 13].map(|()| Ok((true, text_lines(&["The fine is not within your limit"]))))
    );
}

#[test]
fn rule_without_its_input_does_not_apply() {
    let catalog = catalog_with(answer_with_a_limited_fine).expect("the catalog is accepted");

    assert_eq!(
        answer_to_inputs(&catalog, &[], r#"{ "fine": 1000000 }"#),
        Ok((false, text_lines(&["Fine: 1000000"])))
    );
}

#[test]
fn first_rule_that_applies_wins() {
    let catalog = catalog_with(|catalog| {
        answer_with_a_limited_fine(catalog);
        append_query_input(catalog, "allowance", "amount");
        append(
            &mut catalog["types"][0]["refusals"],
            json!({
                "over": { "path": "fine", "input": "allowance" },
                "answer": [{ "text": { "en": "The fine is not within your allowance" } }]
            }),
        );
    })
    .expect("the catalog is accepted");
    let inputs = [("most", "10"), ("allowance", "5")];

    assert_eq!(
        [r#"{ "fine": 12 }"#, r#"{ "fine": 7 }"#]
            .map(|response| answer_to_inputs(&catalog, &inputs, response)),
        [
            "The fine is not within your limit",
            "The fine is not within your allowance",
        ]
        .map(|line| Ok((true, text_lines(&[line]))))
    );
}
