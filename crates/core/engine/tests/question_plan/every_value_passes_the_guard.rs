// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Every value passes the guard".

use nolishido_engine::{PlanRefusal, PlanRequest};

use crate::built_engine::{SECRET_WORD, sample_engine};
use crate::sample_pack::sample_pack;
use crate::shown_plan::{refused, refused_for, values, verdict};

/// All that `refusal` tells, read or printed.
fn told(refusal: &PlanRefusal) -> String {
    let (code, input) = refused(refusal);
    format!("{refusal} {refusal:?} {code} {input:?}")
}

#[test]
fn secret_in_a_value() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();
    let given = [
        // It is no branch either.
        values(&[("branch", SECRET_WORD)]),
        // `most` is not sent.
        values(&[("branch", "central"), ("most", SECRET_WORD)]),
    ];

    let refusals = given.each_ref().map(|given| {
        engine
            .plan(&pack, &PlanRequest::new("branch-loans", "en", given))
            .err()
    });

    assert_eq!(
        refusals
            .each_ref()
            .map(|refusal| refusal.as_ref().map(refused)),
        [
            Some(("Input.Secret", Some("branch".to_owned()))),
            Some(("Input.Secret", Some("most".to_owned()))),
        ]
    );
    let told: Vec<String> = refusals.iter().flatten().map(told).collect();
    assert!(
        !told.concat().contains(SECRET_WORD),
        "a refusal tells the value: {told:?}"
    );
}

#[test]
fn first_secret_in_the_order_of_the_type() {
    let pack = sample_pack().expect("the sample pack loads");

    // The type lists `note` before `book`.
    let given = verdict(
        &sample_engine(),
        &pack,
        "book-search",
        &[("book", SECRET_WORD), ("note", SECRET_WORD)],
    );

    assert_eq!(given, refused_for("Input.Secret", "note"));
}

#[test]
fn value_that_is_too_long_or_turns_its_direction() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let verdicts = ["a".repeat(2_001), "a\u{202E}b".to_owned()]
        .map(|note| verdict(&engine, &pack, "book-search", &[("note", note.as_str())]));

    assert_eq!(
        verdicts,
        [
            refused_for("Input.TooLong", "note"),
            refused_for("Input.DirectionControl", "note"),
        ]
    );
}

#[test]
fn value_under_a_name_that_the_type_lacks() {
    let pack = sample_pack().expect("the sample pack loads");
    let given = values(&[("branch", "central"), ("Branch", SECRET_WORD)]);

    let refusal = sample_engine()
        .plan(&pack, &PlanRequest::new("branch-loans", "en", &given))
        .err();

    assert_eq!(
        refusal.as_ref().map(refused),
        Some(("Input.Unknown", None)),
        "the refusal names no input"
    );
    let told = refusal.as_ref().map_or_default(told);
    assert!(
        !told.contains("Branch") && !told.contains(SECRET_WORD),
        "the refusal tells the name or the value: {told}"
    );
}
