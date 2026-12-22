// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Kinds agree with their own examples": what a kind says of itself fits it, and no alias
//! replaces a value it accepts.

use serde_json::json;

use crate::minimal_catalog::{Edit, append, minimal_catalog_with};
use crate::{refusal, refused};

#[test]
fn example_or_alias_its_kind_refuses_is_refused() {
    let cases: [(&str, Edit, &str); 4] = [
        (
            "an example only part of which matches the pattern",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": "[a-z]+", "hint": { "en": "The name of a room" },
                    "example": "attic-2"
                });
            },
            "/kinds/room/example",
        ),
        (
            "an alias to a value outside the choices",
            |catalog| {
                catalog["kinds"]["branch"]["aliases"] = json!({ "Main branch": "south" });
            },
            "/kinds/branch/aliases/Main branch",
        ),
        (
            "min over max",
            |catalog| {
                catalog["kinds"]["hour"] = json!({
                    "is": "integer", "min": 20, "max": 8, "hint": { "en": "An hour" }
                });
            },
            "/kinds/hour/min",
        ),
        (
            "a repeated choice",
            |catalog| append(&mut catalog["kinds"]["branch"]["values"], json!("central")),
            "/kinds/branch/values/2",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Kind", place)),
            "{case}"
        );
    }
}

#[test]
fn alias_that_hides_a_valid_value_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["kinds"]["shelf"] = json!({
            "is": "choice", "values": ["a", "b"], "hint": { "en": "A shelf" },
            "aliases": { "a": "b" }
        });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Kind", "/kinds/shelf/aliases/a"))
    );
}

#[test]
fn example_of_a_number_kind_is_a_number_it_takes() {
    let place = "/kinds/number/example";
    for (is, example, expected) in [
        ("integer", "20", None),
        ("integer", "21", Some(refused("Catalog.Kind", place))),
        ("integer", "+9", Some(refused("Catalog.Kind", place))),
        ("decimal", "2.5", None),
        ("decimal", "2.", Some(refused("Catalog.Kind", place))),
        ("decimal", ".5", Some(refused("Catalog.Kind", place))),
    ] {
        let catalog = minimal_catalog_with(|catalog| {
            let mut kind = json!({ "is": is, "hint": { "en": "A number" }, "example": example });
            if is == "integer" {
                kind["min"] = json!(8);
                kind["max"] = json!(20);
            }
            catalog["kinds"]["number"] = kind;
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{is} {example}");
    }
}

#[test]
fn example_may_be_an_alias_name() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["kinds"]["branch"]["aliases"] = json!({ "Main branch": "central" });
        catalog["kinds"]["branch"]["example"] = json!("main branch");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn alias_to_its_own_name_is_accepted() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["kinds"]["branch"]["aliases"] = json!({ "central": "central" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}
