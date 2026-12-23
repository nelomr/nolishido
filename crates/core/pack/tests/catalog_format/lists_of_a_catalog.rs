// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Lists of a checked catalog can be read": its topics and profiles, the topic, profiles and
//! routes of each type and whether each input is sent are read as they were written, in the order of the
//! catalog. What is read is compared as JSON.

use nolishido_pack::{Catalog, Mode, Profile, QuestionType, Topic, parse_catalog};
use serde_json::{Value, json};

use crate::sample_previews::{SAMPLE_CATALOG, sample_catalog_with};

/// Gives the sample catalog its topics and the routes of a type in an order that is not the alphabetical
/// one, a profile of each default mode, and a kind with no example.
fn write_in_another_order(catalog: &mut Value) {
    if let Value::Array(topics) = &mut catalog["topics"] {
        topics.reverse();
    }
    catalog["profiles"] = json!(
        [
            ("reader", "balanced"),
            ("librarian", "extended"),
            ("child", "minimal")
        ]
        .map(|(id, mode)| json!({
            "id": id,
            "title": { "en": "A title" },
            "description": { "en": "A description" },
            "default_mode": mode
        }))
    );
    catalog["types"][0]["profiles"] = json!(["reader", "librarian", "child"]);
    catalog["types"][3]["routes"] = json!(["/v1/rooms/{room}/bookings", "/v1/rooms"]);
    if let Value::Object(amount) = &mut catalog["kinds"]["amount"] {
        amount.remove("example");
    }
}

fn read_lists(catalog: &Catalog) -> Value {
    json!({
        "topics": catalog.topics().map(Topic::id).collect::<Vec<_>>(),
        "profiles": catalog.profiles().map(read_profile).collect::<Vec<_>>(),
        "types": catalog
            .question_types()
            .map(|question_type| read_type(catalog, question_type))
            .collect::<Vec<_>>(),
    })
}

fn read_profile(profile: &Profile) -> (&str, &'static str) {
    let mode = match profile.default_mode() {
        Mode::Minimal => "minimal",
        Mode::Balanced => "balanced",
        Mode::Extended => "extended",
        _ => "another",
    };
    (profile.id(), mode)
}

/// The inputs of a type as their name, whether they are sent and the example of their kind.
fn read_type(catalog: &Catalog, question_type: &QuestionType) -> Value {
    json!({
        "id": question_type.id(),
        "topic": question_type.topic(),
        "profiles": question_type.profiles(),
        "routes": question_type.routes(),
        "inputs": question_type
            .inputs()
            .map(|input| (input.name(), input.is_sent(), catalog.example(input)))
            .collect::<Vec<_>>(),
    })
}

/// What is read of the lists of the sample catalog.
fn lists_of_the_sample() -> Value {
    json!({
        "topics": ["loans", "visits"],
        "profiles": [["reader", "balanced"]],
        "types": [
            {
                "id": "branch-loans", "topic": "loans", "profiles": ["reader"],
                "routes": ["/v1/branches/{branch}/loans"],
                "inputs": [["branch", true, "central"], ["most", false, "5.00"]]
            },
            {
                "id": "branch-events", "topic": "visits", "profiles": ["reader"],
                "routes": ["/v1/events"],
                "inputs": [["from", true, "2030-01-15"]]
            },
            {
                "id": "copy-status", "topic": "loans", "profiles": ["reader"],
                "routes": ["/v1/copies"],
                "inputs": [["copy", true, "QA76.north"]]
            },
            {
                "id": "room-booking", "topic": "visits", "profiles": ["reader"],
                "routes": ["/v1/rooms", "/v1/rooms/{room}/bookings"],
                "inputs": []
            }
        ]
    })
}

/// What is read of the lists of the catalog of [`write_in_another_order`].
fn lists_in_another_order() -> Value {
    json!({
        "topics": ["visits", "loans"],
        "profiles": [["reader", "balanced"], ["librarian", "extended"], ["child", "minimal"]],
        "types": [
            {
                "id": "branch-loans", "topic": "loans",
                "profiles": ["reader", "librarian", "child"],
                "routes": ["/v1/branches/{branch}/loans"],
                "inputs": [["branch", true, "central"], ["most", false, null]]
            },
            {
                "id": "branch-events", "topic": "visits", "profiles": ["reader"],
                "routes": ["/v1/events"],
                "inputs": [["from", true, "2030-01-15"]]
            },
            {
                "id": "copy-status", "topic": "loans", "profiles": ["reader"],
                "routes": ["/v1/copies"],
                "inputs": [["copy", true, "QA76.north"]]
            },
            {
                "id": "room-booking", "topic": "visits", "profiles": ["reader"],
                "routes": ["/v1/rooms/{room}/bookings", "/v1/rooms"],
                "inputs": []
            }
        ]
    })
}

#[test]
fn lists_are_read_as_they_were_written() {
    let sample = parse_catalog(SAMPLE_CATALOG.as_bytes()).expect("the catalog is accepted");
    let written = sample_catalog_with(write_in_another_order).expect("the sample catalog is JSON");
    let in_another_order = parse_catalog(written.as_bytes()).expect("the catalog is accepted");

    assert_eq!(
        [read_lists(&sample), read_lists(&in_another_order)],
        [lists_of_the_sample(), lists_in_another_order()]
    );
}
