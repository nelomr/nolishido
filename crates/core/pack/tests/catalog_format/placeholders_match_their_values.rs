// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Placeholders match their values": the placeholders of a template, in every language,
//! are the names of its values.

use serde_json::json;

use crate::minimal_catalog::{Edit, append_query_input, declare_languages, minimal_catalog_with};
use crate::{refusal, refused};

#[test]
fn placeholder_without_a_value_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["text"]["en"] = json!("Open now: {open}, until {until}");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Placeholder", "/types/0/answer/0/text/en"))
    );
}

#[test]
fn value_no_language_uses_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        declare_languages(catalog, &["en", "fr"]);
        catalog["types"][0]["answer"][0]["text"]["fr"] = json!("Ouvert maintenant");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Placeholder", "/types/0/answer/0/text/fr"))
    );
}

#[test]
fn group_and_refusal_match_their_own_values() {
    let cases: [(&str, Edit, &str); 2] = [
        (
            "a group",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"] = json!({
                    "path": "today", "as": "group", "text": { "en": "from {start} to {end}" },
                    "values": { "start": { "path": "start", "as": "text" } }
                });
            },
            "/types/0/answer/0/values/open/text/en",
        ),
        (
            "the answer of a refusal",
            |catalog| {
                catalog["kinds"]["distance"] =
                    json!({ "is": "decimal", "hint": { "en": "A distance" } });
                append_query_input(catalog, "distance", "distance");
                catalog["types"][0]["refusals"] = json!([{
                    "over": { "path": "distance", "input": "distance" },
                    "answer": [{ "text": { "en": "The branch is at {distance}" } }]
                }]);
            },
            "/types/0/refusals/0/answer/0/text/en",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Placeholder", place)),
            "{case}"
        );
    }
}
