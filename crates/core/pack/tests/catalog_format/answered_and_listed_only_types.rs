// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Answered and listed-only types": a question type is answered from one route, or only
//! lists its routes.

use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, append, minimal_catalog_with};
use crate::sample_previews::sample_catalog_with;
use crate::{refusal, refused};

/// A listed-only question type with two routes to display, one with a placeholder.
fn listed_only_type() -> Value {
    json!({
        "id": "branch-booking",
        "topic": "hours",
        "profiles": ["visitor"],
        "title": { "en": "Booking a room of a branch" },
        "examples": { "en": ["How do I book a room?"] },
        "keywords": { "en": ["book a room"] },
        "inputs": [],
        "routes": ["/v1/bookings", "/v1/bookings/{booking}"],
        "listed_only": true
    })
}

#[test]
fn listed_only_type_is_accepted() {
    // The fourth type of the sample is the listed-only one, `room-booking`.
    let catalog = sample_catalog_with(|catalog| {
        let room_booking = catalog["types"][3].clone();
        catalog["types"] = json!([room_booking]);
    })
    .expect("the sample catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn mixed_type_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a listed-only type with an answer",
            |catalog| {
                let mut mixed_type = listed_only_type();
                mixed_type["answer"] = json!([{ "text": { "en": "Ask at the desk" } }]);
                append(&mut catalog["types"], mixed_type);
            },
            "/types/1",
        ),
        (
            "an answered type with two routes",
            |catalog| {
                append(
                    &mut catalog["types"][0]["routes"],
                    json!("/v1/branches/{branch}/today"),
                );
            },
            "/types/0",
        ),
        (
            "an answered type with no answer",
            |catalog| {
                if let Value::Object(question_type) = &mut catalog["types"][0] {
                    question_type.remove("answer");
                }
            },
            "/types/0",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Answer", place)),
            "{case}"
        );
    }
}

#[test]
fn type_neither_answered_nor_only_listed_is_refused() {
    let cases: [(&str, Edit, &str); 5] = [
        (
            "a listed-only type with an input",
            |catalog| {
                let mut listed_type = listed_only_type();
                listed_type["inputs"] = json!([{
                    "name": "nearby", "kind": "branch", "required": false,
                    "description": { "en": "Narrows the answer" },
                    "send": { "in": "query", "name": "nearby" }
                }]);
                append(&mut catalog["types"], listed_type);
            },
            "/types/1",
        ),
        (
            "a listed-only type with an empty answer",
            |catalog| {
                let mut listed_type = listed_only_type();
                listed_type["answer"] = json!([]);
                append(&mut catalog["types"], listed_type);
            },
            "/types/1",
        ),
        (
            "a listed-only type with no route",
            |catalog| {
                let mut listed_type = listed_only_type();
                listed_type["routes"] = json!([]);
                append(&mut catalog["types"], listed_type);
            },
            "/types/1",
        ),
        (
            "an answered type with an empty answer",
            |catalog| catalog["types"][0]["answer"] = json!([]),
            "/types/0",
        ),
        (
            "an answered type with no route",
            |catalog| {
                catalog["types"][0]["inputs"] = json!([]);
                catalog["types"][0]["routes"] = json!([]);
            },
            "/types/0",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Answer", place)),
            "{case}"
        );
    }
}
