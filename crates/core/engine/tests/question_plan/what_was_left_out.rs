// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What was left out".

use crate::built_engine::sample_engine;
use crate::sample_pack::{sample_pack, sample_pack_with, say_what_is_taken_without_most};
use crate::shown_plan::{plan, shown_left_out};

#[test]
fn inputs_with_no_value() {
    let pack = sample_pack_with(say_what_is_taken_without_most)
        .expect("the pack that says what is taken without `most` loads");
    let engine = sample_engine();
    let given: [&[(&str, &str)]; 2] = [
        &[("branch", "central")],
        &[("branch", "central"), ("most", "5.00")],
    ];

    let plans = given.map(|given| plan(&engine, &pack, "branch-loans", given));

    assert_eq!(
        plans
            .each_ref()
            .map(|plan| plan.as_ref().map(shown_left_out)),
        [
            Ok(vec![(
                "most",
                "The highest balance to accept",
                Some("Loans of any balance")
            )]),
            Ok(vec![]),
        ]
    );
}

#[test]
fn input_of_which_the_pack_says_nothing() {
    let pack = sample_pack().expect("the sample pack loads");

    let plan = plan(
        &sample_engine(),
        &pack,
        "branch-loans",
        &[("branch", "central")],
    );

    assert_eq!(
        plan.as_ref().map(shown_left_out),
        Ok(vec![("most", "The highest balance to accept", None)])
    );
}
