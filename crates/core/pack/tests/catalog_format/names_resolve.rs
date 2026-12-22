// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Names resolve": ids and names are well formed and unique where they are declared, and
//! what a member names exists in the catalog.

use serde_json::json;

use crate::minimal_catalog::{Edit, append, append_query_input, minimal_catalog_with};
use crate::{refusal, refused};

#[test]
fn malformed_or_repeated_id_is_refused() {
    let cases: [(&str, Edit, &str); 4] = [
        (
            "two question types of the same id",
            |catalog| {
                let same_type = catalog["types"][0].clone();
                append(&mut catalog["types"], same_type);
            },
            "/types/1/id",
        ),
        (
            "an id with a space",
            |catalog| catalog["types"][0]["id"] = json!("branch hours"),
            "/types/0/id",
        ),
        (
            "two inputs with the same name",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                catalog["types"][0]["inputs"][1]["name"] = json!("branch");
            },
            "/types/0/inputs/1/name",
        ),
        (
            "an input name with a hyphen",
            |catalog| catalog["types"][0]["inputs"][0]["name"] = json!("branch-name"),
            "/types/0/inputs/0/name",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Id", place)),
            "{case}"
        );
    }
}

#[test]
fn repeated_wire_name_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "two query inputs under one name",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                append_query_input(catalog, "other", "branch");
                catalog["types"][0]["inputs"][2]["send"]["name"] = json!("nearby");
            },
            "/types/0/inputs/2/send/name",
        ),
        (
            "two path inputs under one name",
            |catalog| {
                let mut other_input = catalog["types"][0]["inputs"][0].clone();
                other_input["name"] = json!("other");
                append(&mut catalog["types"][0]["inputs"], other_input);
            },
            "/types/0/inputs/1/send/name",
        ),
        (
            "a split whose rest is another query input",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": "[a-z.]+", "hint": { "en": "A floor and a room" }
                });
                append_query_input(catalog, "nearby", "branch");
                append_query_input(catalog, "room", "room");
                catalog["types"][0]["inputs"][2]["send"]["split"] =
                    json!({ "at": ".", "rest": "nearby" });
            },
            "/types/0/inputs/2/send/split/rest",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Id", place)),
            "{case}"
        );
    }
}

#[test]
fn aliases_that_differ_only_in_case_are_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["kinds"]["branch"]["aliases"] =
            json!({ "Central": "central", "central": "central" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Id", "/kinds/branch/aliases"))
    );
}

#[test]
fn unknown_reference_is_refused() {
    let cases: [(&str, Edit, &str); 7] = [
        (
            "a topic",
            |catalog| catalog["types"][0]["topic"] = json!("unknown"),
            "/types/0/topic",
        ),
        (
            "a profile",
            |catalog| append(&mut catalog["types"][0]["profiles"], json!("unknown")),
            "/types/0/profiles/1",
        ),
        (
            "a scope",
            |catalog| catalog["types"][0]["scope"] = json!("unknown"),
            "/types/0/scope",
        ),
        (
            "a kind",
            |catalog| catalog["types"][0]["inputs"][0]["kind"] = json!("unknown"),
            "/types/0/inputs/0/kind",
        ),
        (
            "a table",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"] =
                    json!({ "path": "state", "as": "words", "table": "unknown" });
            },
            "/types/0/answer/0/values/open/table",
        ),
        (
            "a word",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"]["null"] = json!("unknown");
            },
            "/types/0/answer/0/values/open/null",
        ),
        (
            "the input of a refusal rule",
            |catalog| {
                catalog["types"][0]["refusals"] = json!([{
                    "over": { "path": "distance", "input": "unknown" },
                    "answer": [{ "text": { "en": "The branch is too far" } }]
                }]);
            },
            "/types/0/refusals/0/over/input",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Reference", place)),
            "{case}"
        );
    }
}

#[test]
fn malformed_id_of_a_word_a_table_or_a_kind_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a word",
            |catalog| catalog["words"]["Minutes"] = json!({ "en": " minutes" }),
            "/words",
        ),
        (
            "a table",
            |catalog| catalog["tables"] = json!({ "Names": { "central": { "en": "Central" } } }),
            "/tables",
        ),
        (
            "a kind",
            |catalog| {
                catalog["kinds"]["Distance"] =
                    json!({ "is": "decimal", "hint": { "en": "A distance" } });
            },
            "/kinds",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Id", place)),
            "{case}"
        );
    }
}

#[test]
fn id_or_name_outside_its_shape_is_refused() {
    let cases: [(&str, Edit, Option<&str>); 6] = [
        (
            "an id of 64 characters",
            |catalog| catalog["types"][0]["id"] = json!("a".repeat(64)),
            None,
        ),
        (
            "an id of 65 characters",
            |catalog| catalog["types"][0]["id"] = json!("a".repeat(65)),
            Some("/types/0/id"),
        ),
        (
            "an input name of 64 characters",
            |catalog| catalog["types"][0]["inputs"][0]["name"] = json!("a".repeat(64)),
            None,
        ),
        (
            "an input name of 65 characters",
            |catalog| catalog["types"][0]["inputs"][0]["name"] = json!("a".repeat(65)),
            Some("/types/0/inputs/0/name"),
        ),
        (
            "a wire name with a hyphen",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                catalog["types"][0]["inputs"][1]["send"]["name"] = json!("near-by");
            },
            Some("/types/0/inputs/1/send/name"),
        ),
        (
            "a rest with a hyphen",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": "[a-z.]+", "hint": { "en": "A floor and a room" }
                });
                append_query_input(catalog, "floor", "room");
                catalog["types"][0]["inputs"][1]["send"]["split"] =
                    json!({ "at": ".", "rest": "room-name" });
            },
            Some("/types/0/inputs/1/send/split/rest"),
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            place.map(|place| refused("Catalog.Id", place)),
            "{case}"
        );
    }
}

#[test]
fn repeated_topic_scope_or_profile_is_refused() {
    let cases: [(&str, Edit, &str); 4] = [
        (
            "two topics of the same id",
            |catalog| {
                let same_topic = catalog["topics"][0].clone();
                append(&mut catalog["topics"], same_topic);
            },
            "/topics/1/id",
        ),
        (
            "two scopes of the same id",
            |catalog| {
                let scope = json!({
                    "id": "coast", "title": { "en": "The coast" }, "keywords": { "en": ["coast"] }
                });
                catalog["scopes"] = json!([scope, scope]);
            },
            "/scopes/1/id",
        ),
        (
            "two profiles of the same id",
            |catalog| {
                let same_profile = catalog["profiles"][0].clone();
                append(&mut catalog["profiles"], same_profile);
            },
            "/profiles/1/id",
        ),
        (
            "a profile twice in a question type",
            |catalog| append(&mut catalog["types"][0]["profiles"], json!("visitor")),
            "/types/0/profiles/1",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Id", place)),
            "{case}"
        );
    }
}

#[test]
fn unknown_unit_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["values"]["open"] =
            json!({ "path": "walk", "as": "text", "unit": "minutes" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused(
            "Catalog.Reference",
            "/types/0/answer/0/values/open/unit"
        ))
    );
}

#[test]
fn malformed_name_of_a_value_is_refused() {
    // No text can hold such a name as a placeholder, so the values also differ from the placeholders.
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["values"]["open-now"] =
            json!({ "path": "open", "as": "flag" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Id", "/types/0/answer/0/values"))
    );
}
