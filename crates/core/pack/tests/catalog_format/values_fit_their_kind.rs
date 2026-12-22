// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Values fit their kind": a value is sent only when its kind accepts it, whole and as given,
//! and a refusal names its input and never the value.

use nolishido_pack::build_request;
use serde_json::json;

use crate::built_requests::{
    append_unsent_limit, refusal_parts, request_of, take_only_query_inputs, wrong_value,
};
use crate::rendered_answers::{catalog_with, given_inputs};

#[test]
fn empty_value_is_refused() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["name"] =
            json!({ "is": "pattern", "pattern": "[a-z]*", "hint": { "en": "A name" } });
        take_only_query_inputs(catalog, &[("floor", "name"), ("room", "name")]);
        catalog["types"][0]["inputs"][0]["required"] = json!(true);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&catalog, &[("floor", "")]),
            request_of(&catalog, &[("floor", "attic"), ("room", "")]),
        ],
        [Err(wrong_value("floor")), Err(wrong_value("room"))]
    );
}

#[test]
fn refusal_does_not_repeat_the_value() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["height"] = json!({ "is": "decimal", "hint": { "en": "A height" } });
        take_only_query_inputs(catalog, &[("floor", "height")]);
        catalog["types"][0]["inputs"][0]["send"]["name"] = json!("f");
        append_unsent_limit(catalog);
    })
    .expect("the catalog is accepted");

    // Of each refusal, also whether its texts hold a word of the value.
    assert_eq!(
        ["floor", "most"].map(|input| {
            let inputs = given_inputs(&[(input, "n0t-a-number")]);
            build_request(&catalog, "branch-hours", &inputs).map_err(|error| {
                let texts = format!("{error} {error:?}");
                let repeats_the_value = texts.contains("n0t") || texts.contains("number");
                (refusal_parts(&error), repeats_the_value)
            })
        }),
        [
            Err((wrong_value("floor"), false)),
            Err((wrong_value("most"), false)),
        ]
    );
}

#[test]
fn whole_value_must_match_the_pattern() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["code"] = json!({
            "is": "pattern", "pattern": "[a-z]{3}|[0-9]{2}", "hint": { "en": "A room code" }
        });
        take_only_query_inputs(catalog, &[("room", "code")]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        ["abc", "abcd", "x12", "12\n"].map(|room| request_of(&catalog, &[("room", room)])),
        [
            Ok("/v1/rooms?room=abc".to_owned()),
            Err(wrong_value("room")),
            Err(wrong_value("room")),
            Err(wrong_value("room")),
        ]
    );
}

#[test]
fn range_limits_are_inclusive() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["seats"] = json!({
            "is": "integer", "min": 10, "max": 400, "hint": { "en": "A number of seats" }
        });
        take_only_query_inputs(catalog, &[("seats", "seats")]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        ["9", "10", "400", "401", "-10", "1e2"]
            .map(|seats| request_of(&catalog, &[("seats", seats)])),
        [
            Err(wrong_value("seats")),
            Ok("/v1/rooms?seats=10".to_owned()),
            Ok("/v1/rooms?seats=400".to_owned()),
            Err(wrong_value("seats")),
            Err(wrong_value("seats")),
            Err(wrong_value("seats")),
        ]
    );
}

#[test]
fn integers_as_they_are_sent() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["seats"] = json!({
            "is": "integer", "min": 0, "max": 400, "hint": { "en": "A number of seats" }
        });
        catalog["kinds"]["code"] =
            json!({ "is": "pattern", "pattern": "[0-9]+", "hint": { "en": "A room code" } });
        catalog["kinds"]["height"] = json!({ "is": "decimal", "hint": { "en": "A height" } });
        take_only_query_inputs(
            catalog,
            &[
                ("seats", "seats"),
                ("sizes", "seats"),
                ("room", "code"),
                ("height", "height"),
            ],
        );
        catalog["types"][0]["inputs"][1]["max_items"] = json!(2);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            ("seats", "007"),
            ("seats", "000"),
            ("sizes", "01,002"),
            ("room", "007"),
            ("height", "00.50")
        ]
        .map(|given| request_of(&catalog, &[given])),
        [
            Ok("/v1/rooms?seats=7".to_owned()),
            Ok("/v1/rooms?seats=0".to_owned()),
            Ok("/v1/rooms?sizes=1%2C2".to_owned()),
            Ok("/v1/rooms?room=007".to_owned()),
            Ok("/v1/rooms?height=00.50".to_owned()),
        ]
    );
}

#[test]
fn value_outside_the_choices_is_refused() {
    let catalog = catalog_with(|catalog| take_only_query_inputs(catalog, &[("near", "branch")]))
        .expect("the catalog is accepted");

    assert_eq!(
        ["south", " central"].map(|branch| request_of(&catalog, &[("near", branch)])),
        [Err(wrong_value("near")), Err(wrong_value("near"))]
    );
}

#[test]
fn length_of_a_value_counts_characters() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["word"] =
            json!({ "is": "pattern", "pattern": "[^,]+", "hint": { "en": "A word" } });
        take_only_query_inputs(catalog, &[("word", "word"), ("words", "word")]);
        catalog["types"][0]["inputs"][1]["max_items"] = json!(2);
    })
    .expect("the catalog is accepted");
    let longest = "é".repeat(1_024);
    let too_long = "é".repeat(1_025);
    let sent = "%C3%A9".repeat(1_024);

    // Only whether each request is the whole expected one, so that a failure does not print it.
    assert_eq!(
        [
            request_of(&catalog, &[("word", &longest)])
                .map(|request| request == format!("/v1/rooms?word={sent}")),
            request_of(&catalog, &[("word", &too_long)]).map(|_| false),
            request_of(&catalog, &[("words", &format!("{longest},a"))])
                .map(|request| request == format!("/v1/rooms?words={sent}%2Ca")),
            request_of(&catalog, &[("words", &format!("{too_long},a"))]).map(|_| false),
        ],
        [
            Ok(true),
            Err(wrong_value("word")),
            Ok(true),
            Err(wrong_value("words")),
        ]
    );
}
