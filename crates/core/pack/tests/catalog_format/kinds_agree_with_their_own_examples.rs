// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Kinds agree with their own examples": what a kind says of itself fits it, and no alias
//! replaces a value it accepts.

use serde_json::{Value, json};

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

/// The minimal catalog in `schema` with one more kind, of the form `form`, whose alias `name` stands for
/// `target`.
fn catalog_with_alias(
    schema: u64,
    form: &Value,
    name: &str,
    target: &str,
) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(schema);
        let mut kind = form.clone();
        kind["hint"] = json!({ "en": "A shelf" });
        kind["aliases"] = json!({ name: target });
        catalog["kinds"]["shelf"] = kind;
    })
}

#[test]
fn alias_that_is_another_value_in_another_case_is_refused() {
    for (form, name, another_value, same_value) in [
        (
            json!({ "is": "choice", "values": ["LAW", "ART"] }),
            "law",
            "ART",
            "LAW",
        ),
        (
            json!({ "is": "choice", "values": ["Law", "Art"] }),
            "LAW",
            "Art",
            "Law",
        ),
        (
            json!({ "is": "pattern", "pattern": "[A-Z]{3}" }),
            "law",
            "ART",
            "LAW",
        ),
        (
            json!({ "is": "pattern", "pattern": "[a-z]{3}" }),
            "LAW",
            "art",
            "law",
        ),
        (
            json!({ "is": "pattern", "pattern": "[A-Z][a-z]{2}" }),
            "law",
            "Art",
            "Law",
        ),
    ] {
        let refusal_at_the_alias = refused("Catalog.Kind", &format!("/kinds/shelf/aliases/{name}"));
        for (schema, target, expected) in [
            (1, another_value, Some(&refusal_at_the_alias)),
            (2, another_value, Some(&refusal_at_the_alias)),
            (1, same_value, None),
            (2, same_value, None),
        ] {
            let catalog = catalog_with_alias(schema, &form, name, target)
                .expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog).as_ref(),
                expected,
                "{form} with {name} for {target}, in schema {schema}"
            );
        }
    }
}

#[test]
fn alias_in_another_case_is_judged_by_the_most_nested_pattern() {
    // One group more is refused.
    let pattern = format!("{}[A-Z]{{3}}{}", "(?:".repeat(32), ")".repeat(32));
    let form = json!({ "is": "pattern", "pattern": pattern });

    let refusals = ["ART", "LAW"].map(|target| {
        let catalog =
            catalog_with_alias(2, &form, "law", target).expect("the minimal catalog is JSON");
        refusal(&catalog)
    });

    assert_eq!(
        refusals,
        [
            Some(refused("Catalog.Kind", "/kinds/shelf/aliases/law")),
            None
        ]
    );
}

#[test]
fn alias_from_a_value_to_the_same_one_in_another_case_is_refused() {
    let form = json!({ "is": "choice", "values": ["law", "LAW"] });
    let catalog = catalog_with_alias(2, &form, "law", "LAW").expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Kind", "/kinds/shelf/aliases/law"))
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
