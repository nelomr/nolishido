// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Bounded catalog": at most 100 kinds, 1,000 entries in any other list or map, 100,000
//! JSON values and 65,536 characters to match with patterns.

use serde_json::{Map, Value, json};

use crate::minimal_catalog::{
    Edit, MINIMAL_CATALOG, append, append_query_input, minimal_catalog_with,
};
use crate::{refusal, refused};

/// A `pattern` kind with 63 aliases of 512 characters each, 12 of the name and 500 of the target, and
/// an example of `example_length`: 32,768 characters to match with an example of 512. The pattern
/// accepts the example and the targets and no name; `é` takes two bytes, so bytes add up to more.
fn kind_with_texts_to_match(example_length: usize) -> Value {
    let aliases: Map<String, Value> = (0..63)
        .map(|index| (format!("{index:012}"), json!("é".repeat(500))))
        .collect();
    json!({
        "is": "pattern",
        "pattern": "[^0-9]+",
        "hint": { "en": "The name of a room" },
        "example": "é".repeat(example_length),
        "aliases": aliases
    })
}

/// The minimal catalog with `added_kinds` more kinds and a table of `table_entries` entries.
fn catalog_with_entries(
    added_kinds: usize,
    table_entries: usize,
) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        for index in 0..added_kinds {
            catalog["kinds"][format!("distance-{index}")] =
                json!({ "is": "decimal", "hint": { "en": "A distance" } });
        }
        let table: Map<String, Value> = (0..table_entries)
            .map(|index| (format!("state_{index}"), json!({ "en": "Open" })))
            .collect();
        catalog["tables"] = json!({ "states": table });
    })
}

#[test]
fn texts_to_match_add_up_to_the_limit() {
    for (characters, last_example_length, expected) in [
        (65_536, 512, None),
        (65_537, 513, Some(refused("Catalog.Limit", "/kinds"))),
    ] {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["kinds"]["room"] = kind_with_texts_to_match(512);
            catalog["kinds"]["shelf"] = kind_with_texts_to_match(last_example_length);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            expected,
            "{characters} characters to match"
        );
    }
}

#[test]
fn too_many_entries_are_refused() {
    for (case, added_kinds, table_entries, place) in [
        ("101 kinds", 100, 1, "/kinds"),
        ("a table of 1,001 entries", 0, 1_001, "/tables/states"),
    ] {
        let catalog =
            catalog_with_entries(added_kinds, table_entries).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Limit", place)),
            "{case}"
        );
    }
}

#[test]
fn exactly_the_limits_is_accepted() {
    let catalog = catalog_with_entries(99, 1_000).expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn too_many_entries_in_a_kind_or_a_question_type_are_refused() {
    let cases: [(&str, Edit, &str); 5] = [
        (
            "choices",
            |catalog| {
                let choices: Vec<String> =
                    (0..1_001).map(|index| format!("desk {index}")).collect();
                catalog["kinds"]["desk"] = json!({
                    "is": "choice", "values": choices, "hint": { "en": "A desk" }
                });
            },
            "/kinds/desk/values",
        ),
        (
            "aliases",
            |catalog| {
                let aliases: Map<String, Value> = (0..1_001)
                    .map(|index| (format!("Desk {index}"), json!("central")))
                    .collect();
                catalog["kinds"]["branch"]["aliases"] = json!(aliases);
            },
            "/kinds/branch/aliases",
        ),
        (
            "inputs",
            |catalog| {
                for index in 1..1_001 {
                    append_query_input(catalog, &format!("nearby_{index}"), "branch");
                }
            },
            "/types/0/inputs",
        ),
        (
            "blocks of an answer",
            |catalog| {
                let block = catalog["types"][0]["answer"][0].clone();
                catalog["types"][0]["answer"] = json!(vec![block; 1_001]);
            },
            "/types/0/answer",
        ),
        (
            "examples in one language",
            |catalog| {
                catalog["types"][0]["examples"]["en"] = json!(vec!["Is it open?"; 1_001]);
            },
            "/types/0/examples/en",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Limit", place)),
            "1,001 {case}"
        );
    }
}

/// The JSON values written in `value`: itself and every one inside it, at any depth. Names are none.
fn count_values(value: &Value) -> usize {
    1 + match value {
        Value::Array(entries) => entries.iter().map(count_values).sum::<usize>(),
        Value::Object(members) => members.values().map(count_values).sum(),
        _ => 0,
    }
}

/// The minimal catalog filled up to `values` JSON values: 99 more kinds of 1,000 choices each, then as
/// many examples of the question type as are missing, which are fewer than 1,000.
fn catalog_of_values(values: usize) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        let choices: Vec<String> = (0..1_000).map(|index| format!("desk {index}")).collect();
        let kind = json!({ "is": "choice", "values": choices, "hint": { "en": "A desk" } });
        for index in 0..99 {
            catalog["kinds"][format!("desk-{index}")] = kind.clone();
        }
        let missing = values.saturating_sub(count_values(catalog));
        if let Value::Array(examples) = &mut catalog["types"][0]["examples"]["en"] {
            examples.extend(vec![json!("Is it open?"); missing]);
        }
    })
}

#[test]
fn values_add_up_to_the_limit() {
    for (values, expected) in [
        (100_000, None),
        (100_001, Some(refused("Catalog.Limit", ""))),
    ] {
        let catalog = catalog_of_values(values).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{values} values");
    }
}

#[test]
fn value_of_every_json_type_counts_towards_the_limit() {
    // Two faults on purpose: the values are counted before the unknown member that lists them is read.
    for (case, value) in [
        ("null", "null"),
        ("a negative number", "-1"),
        ("a fraction", "0.5"),
        ("a whole number", "1"),
        ("a boolean", "true"),
        ("a text", r#""open""#),
        ("an empty list", "[]"),
        ("an empty object", "{}"),
    ] {
        let values = vec![value; 100_000].join(",");
        let catalog = MINIMAL_CATALOG.replacen('{', &format!(r#"{{ "seasons": [{values}],"#), 1);

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Limit", "")),
            "{case}"
        );
    }
}

/// Adds to the minimal catalog a table, a scope, a refusal rule and a listed-only question type, so it
/// holds every list and map.
fn add_every_list(catalog: &mut Value) {
    catalog["tables"] = json!({ "states": {} });
    catalog["scopes"] = json!([
        { "id": "coast", "title": { "en": "The coast" }, "keywords": { "en": ["coast"] } }
    ]);
    let mut listed_type = catalog["types"][0].clone();
    if let Value::Object(members) = &mut listed_type {
        members.remove("answer");
    }
    listed_type["id"] = json!("branch-booking");
    listed_type["inputs"] = json!([]);
    listed_type["listed_only"] = json!(true);
    catalog["kinds"]["distance"] = json!({ "is": "decimal", "hint": { "en": "A distance" } });
    append_query_input(catalog, "distance", "distance");
    catalog["types"][0]["refusals"] = json!([{
        "over": { "path": "distance", "input": "distance" },
        "answer": [{ "text": { "en": "The branch is too far" } }]
    }]);
    append(&mut catalog["types"], listed_type);
}

/// Repeats the first entry of `member`, a list or a map, until it holds 1,001; each under an id or a
/// name of its own, when it has one.
fn fill_over_the_limit(member: &mut Value) {
    match member {
        Value::Array(entries) => {
            for index in entries.len()..1_001 {
                let mut entry = entries[0].clone();
                if let Some(id) = entry.get_mut("id") {
                    *id = json!(format!("entry-{index}"));
                }
                entries.push(entry);
            }
        }
        Value::Object(members) => {
            let entry = members.values().next().cloned().unwrap_or_default();
            for index in members.len()..1_001 {
                members.insert(format!("entry_{index}"), entry.clone());
            }
        }
        _ => {}
    }
}

#[test]
fn list_or_map_of_1001_entries_is_refused_where_it_is() {
    // A language or a profile repeated, a text in undeclared languages and values no text names are
    // faults too, but later ones.
    for place in [
        "/languages",
        "/words",
        "/tables",
        "/scopes",
        "/topics",
        "/profiles",
        "/types",
        "/types/0/profiles",
        "/types/1/routes",
        "/types/0/refusals",
        "/types/0/refusals/0/answer",
        "/types/0/answer/0/values",
        "/types/0/title",
        "/types/0/keywords",
    ] {
        let catalog = minimal_catalog_with(|catalog| {
            add_every_list(catalog);
            if let Some(member) = catalog.pointer_mut(place) {
                fill_over_the_limit(member);
            }
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Limit", place)),
            "{place}"
        );
    }
}
