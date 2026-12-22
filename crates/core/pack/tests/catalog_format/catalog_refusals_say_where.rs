// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Catalog refusals say where": a refusal carries the place of its fault, a line and column
//! or a JSON Pointer, with no hidden character of the catalog in it.

use serde_json::json;

use crate::minimal_catalog::{Edit, MINIMAL_CATALOG, append, minimal_catalog_with};
use crate::{refusal, refused};

#[test]
fn place_of_a_fault() {
    let unknown_topic = minimal_catalog_with(|catalog| {
        let mut second_type = catalog["types"][0].clone();
        second_type["id"] = json!("branch-address");
        second_type["topic"] = json!("addresses");
        append(&mut catalog["types"], second_type);
    })
    .expect("the minimal catalog is JSON");

    for (case, catalog, expected) in [
        (
            "the unknown topic of the second question type",
            unknown_topic,
            Some(refused("Catalog.Reference", "/types/1/topic")),
        ),
        (
            "an unknown member in a question type",
            MINIMAL_CATALOG.replace(
                r#""id": "branch-hours","#,
                r#""id": "branch-hours", "colour": "green","#,
            ),
            Some(refused("Catalog.Shape", "line 31, column 36")),
        ),
        (
            "an unknown member in a flag value",
            MINIMAL_CATALOG.replace(
                r#"{ "path": "open", "as": "flag" }"#,
                r#"{ "colour": "green", "path": "open", "as": "flag" }"#,
            ),
            Some(refused("Catalog.Shape", "line 51, column 30")),
        ),
    ] {
        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}

#[test]
fn refused_key_does_not_reach_the_terminal_raw() {
    let cases: [(&str, Edit, &str, &str); 3] = [
        (
            "an escape character in a table key",
            |catalog| {
                catalog["tables"] =
                    json!({ "states": { "part\u{1B}ly_open": { "en": "Partly open" } } });
            },
            "Catalog.Text",
            "/tables/states",
        ),
        (
            "an escape character in the id of a decimal kind with a pattern",
            |catalog| {
                catalog["kinds"]["dist\u{1B}ance"] = json!({
                    "is": "decimal", "hint": { "en": "A distance" }, "pattern": "[0-9]+"
                });
            },
            "Catalog.Shape",
            "/kinds",
        ),
        (
            "a joiner in the name of an alias to a value outside the choices",
            |catalog| {
                catalog["kinds"]["branch"]["aliases"] = json!({ "River\u{200D}side": "south" });
            },
            "Catalog.Kind",
            "/kinds/branch/aliases",
        ),
    ];

    for (case, edit, code, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(refusal(&catalog), Some(refused(code, place)), "{case}");
    }
}
