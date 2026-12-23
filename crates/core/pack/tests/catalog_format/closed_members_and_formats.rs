// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Closed members and formats": a catalog holds only what the format defines, each member
//! with its JSON type and range. A fault of the JSON itself is placed by line and column, so its catalog
//! is written as text, with the faulty member at the start of a line where it can be.

use serde_json::json;

use crate::minimal_catalog::{Edit, MINIMAL_CATALOG, append_query_input, minimal_catalog_with};
use crate::{refusal, refused};

/// The minimal catalog with a `decimal` kind, unused, that holds `member` at the start of line 12.
fn with_decimal_kind_member(member: &str) -> String {
    MINIMAL_CATALOG.replace(
        r#""kinds": {"#,
        &format!(
            r#""kinds": {{ "distance": {{ "is": "decimal", "hint": {{ "en": "A distance" }},
{member} }},"#
        ),
    )
}

/// The minimal catalog whose `flag` value holds `member` at the start of line 52.
fn with_flag_value_member(member: &str) -> String {
    MINIMAL_CATALOG.replace(r#""as": "flag""#, &format!("\"as\": \"flag\",\n{member}"))
}

/// The minimal catalog whose `flag` value has a path of `length` characters: names of one letter, the last
/// one of two when `length` is even.
fn with_flag_value_path_of(length: usize) -> String {
    let last_name = if length.is_multiple_of(2) { "ab" } else { "a" };
    let path = "a.".repeat((length - 1) / 2) + last_name;
    MINIMAL_CATALOG.replace(r#""path": "open""#, &format!(r#""path": "{path}""#))
}

#[test]
fn unknown_member_is_refused() {
    let texts = [
        (
            "an unknown member in a question type",
            MINIMAL_CATALOG.replace(
                r#""topic": "hours","#,
                "\"topic\": \"hours\",\n\"notes\": \"none\",",
            ),
            "line 33, column 7",
        ),
        (
            "an unknown member in a decimal kind",
            with_decimal_kind_member(r#""scale": 2"#),
            "line 12, column 7",
        ),
        (
            "an unknown member in a flag value",
            with_flag_value_member(r#""scale": 2"#),
            "line 52, column 7",
        ),
    ];
    let misplaced: [(&str, Edit, &str); 3] = [
        (
            "before in a list without a table",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"] =
                    json!({ "path": "days", "as": "list", "before": "." });
            },
            "/types/0/answer/0/values/open/before",
        ),
        (
            "from in a block without rows",
            |catalog| catalog["types"][0]["answer"][0]["from"] = json!("end"),
            "/types/0/answer/0/from",
        ),
        (
            "unavailable in a block without rows",
            |catalog| {
                catalog["types"][0]["answer"][0]["unavailable"] =
                    json!({ "en": "No opening hours" });
            },
            "/types/0/answer/0/unavailable",
        ),
    ];

    for (case, catalog, place) in texts {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
    for (case, edit, place) in misplaced {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn schema_2_takes_no_other_member() {
    let catalog = MINIMAL_CATALOG.replace(r#""catalog_schema": 1"#, r#""catalog_schema": 2"#);
    let unknown_in_an_input = catalog.replace(
        r#""kind": "branch","#,
        "\"kind\": \"branch\",\n\"notes\": [],",
    );
    let marks_in_a_question_type = catalog.replace(
        r#""topic": "hours","#,
        "\"topic\": \"hours\",\n\"marks\": { \"en\": [\"branch\"] },",
    );

    for (case, catalog, place) in [
        ("an input", unknown_in_an_input, "line 41, column 7"),
        ("a type", marks_in_a_question_type, "line 33, column 7"),
    ] {
        let expected = Some(refused("Catalog.Shape", place));
        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}

#[test]
fn member_given_as_null_is_refused() {
    // The input with no `send` is used by a refusal rule, so its `null` is the only fault.
    let null_send = MINIMAL_CATALOG
        .replace(
            r#""kinds": {"#,
            r#""kinds": { "distance": { "is": "decimal", "hint": { "en": "A distance" } },"#,
        )
        .replace(
            r#""inputs": ["#,
            r#""inputs": [ { "name": "distance", "kind": "distance", "required": false,
"send": null, "description": { "en": "The longest distance" } },"#,
        )
        .replace(
            r#""answer": ["#,
            r#""refusals": [ { "over": { "path": "distance", "input": "distance" },
"answer": [ { "text": { "en": "The branch is too far" } } ] } ], "answer": ["#,
        );

    for (case, catalog, place) in [
        (
            "pattern in a decimal kind",
            with_decimal_kind_member(r#""pattern": null"#),
            "line 12, column 15",
        ),
        ("send in an input", null_send, "line 38, column 12"),
        (
            "else in a value",
            with_flag_value_member(r#""else": null"#),
            "line 52, column 12",
        ),
    ] {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn object_given_as_an_array_is_refused() {
    for (case, catalog, place) in [
        (
            "a topic",
            MINIMAL_CATALOG.replace(
                r#"{ "id": "hours", "title": { "en": "Opening hours" } }"#,
                r#"["hours", { "en": "Opening hours" }]"#,
            ),
            "line 19, column 4",
        ),
        (
            "a decimal kind",
            MINIMAL_CATALOG.replace(
                r#""kinds": {"#,
                "\"kinds\": {\n\"distance\": [\"decimal\", { \"en\": \"A distance\" }],",
            ),
            "line 12, column 12",
        ),
        (
            "a flag value",
            MINIMAL_CATALOG.replace(r#"{ "path": "open", "as": "flag" }"#, r#"["open", "flag"]"#),
            "line 51, column 20",
        ),
    ] {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn value_out_of_its_range_is_refused() {
    let negative_min = MINIMAL_CATALOG.replace(
        r#""kinds": {"#,
        r#""kinds": { "hour": { "is": "integer", "max": 23, "hint": { "en": "An hour" },
"min": -1 },"#,
    );
    let out_of_range: [(&str, Edit, &str); 4] = [
        (
            "max_items of 0",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                catalog["types"][0]["inputs"][1]["max_items"] = json!(0);
            },
            "/types/0/inputs/1/max_items",
        ),
        (
            "max_items of 1,001",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                catalog["types"][0]["inputs"][1]["max_items"] = json!(1_001);
            },
            "/types/0/inputs/1/max_items",
        ),
        (
            "max of 9007199254740992",
            |catalog| {
                catalog["kinds"]["hour"] = json!({
                    "is": "integer", "min": 0, "max": 9_007_199_254_740_992_u64,
                    "hint": { "en": "An hour" }
                });
            },
            "/kinds/hour/max",
        ),
        (
            "before of two characters",
            |catalog| {
                catalog["tables"] = json!({ "names": { "central": { "en": "Central" } } });
                catalog["types"][0]["answer"][0]["values"]["open"] =
                    json!({ "path": "branch", "as": "name", "table": "names", "before": ".." });
            },
            "/types/0/answer/0/values/open/before",
        ),
    ];

    assert_eq!(
        refusal(&negative_min),
        Some(refused("Catalog.Shape", "line 12, column 9")),
        "min of -1"
    );
    for (case, edit, place) in out_of_range {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
    let too_long = refused("Catalog.Shape", "/types/0/answer/0/values/open/path");
    for (length, expected) in [(512, None), (513, Some(too_long))] {
        let catalog = with_flag_value_path_of(length);
        assert_eq!(refusal(&catalog), expected, "path of {length} characters");
    }
}

#[test]
fn empty_list_is_refused() {
    let cases: [(&str, Edit, &str); 4] = [
        (
            "no question type",
            |catalog| catalog["types"] = json!([]),
            "/types",
        ),
        (
            "no topic",
            |catalog| catalog["topics"] = json!([]),
            "/topics",
        ),
        (
            "no profile",
            |catalog| catalog["profiles"] = json!([]),
            "/profiles",
        ),
        (
            "a choice with no value",
            |catalog| catalog["kinds"]["branch"]["values"] = json!([]),
            "/kinds/branch/values",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn unknown_value_format_is_refused() {
    let cases: [(&str, Edit, &str); 2] = [
        (
            "an undefined format",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"]["as"] = json!("date");
            },
            "/types/0/answer/0/values/open/as",
        ),
        (
            "a group among the values of a group",
            |catalog| {
                let inner = json!({
                    "path": "today", "as": "group", "text": { "en": "from {start}" },
                    "values": { "start": { "path": "start", "as": "text" } }
                });
                catalog["types"][0]["answer"][0]["values"]["open"] = json!({
                    "path": "week", "as": "group", "text": { "en": "today {today}" },
                    "values": { "today": inner }
                });
            },
            "/types/0/answer/0/values/open/values/today/as",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn unknown_default_mode_is_refused() {
    let unknown_mode =
        minimal_catalog_with(|catalog| catalog["profiles"][0]["default_mode"] = json!("full"))
            .expect("the minimal catalog is JSON");
    let mode_as_object = MINIMAL_CATALOG.replace(r#""balanced""#, r#"{ "minimal": null }"#);

    for (case, catalog, place) in [
        ("another mode", unknown_mode, "/profiles/0/default_mode"),
        ("a mode as an object", mode_as_object, "line 26, column 22"),
    ] {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn repeated_name_is_refused() {
    let catalog = MINIMAL_CATALOG.replace(
        r#""yes": { "en": "yes" },"#,
        "\"yes\": { \"en\": \"yes\" },\n\"yes\": { \"en\": \"yes\" },",
    );

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Shape", "line 6, column 22"))
    );
}

#[test]
fn every_value_format_takes_its_own_members() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["words"]["minutes"] = json!({ "en": " minutes" });
        catalog["tables"] = json!({ "names": { "central": { "en": "Central" } } });
        catalog["types"][0]["answer"][0] = json!({
            "text": { "en": "{open}, {walk}, {state}, {name}, {nearby}, {today}" },
            "values": {
                "open": { "path": "open", "as": "flag" },
                "walk": { "path": "walk", "as": "text", "unit": "minutes" },
                "state": { "path": "state", "as": "words", "table": "names" },
                "name": { "path": "name", "as": "name", "table": "names", "before": "." },
                "nearby": { "path": "nearby", "as": "list", "table": "names", "before": "." },
                "today": {
                    "path": "today", "as": "group", "text": { "en": "from {start}" },
                    "values": { "start": { "path": "start", "as": "text" } }
                }
            }
        });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn path_is_a_dot_or_member_names_joined_by_dots() {
    let place = "/types/0/answer/0/values/open/path";
    for (case, path, expected) in [
        ("the value itself", ".".to_owned(), None),
        (
            "a second name of 64 characters",
            format!("today.{}", "a".repeat(64)),
            None,
        ),
        (
            "a name of 65 characters",
            "a".repeat(65),
            Some(refused("Catalog.Shape", place)),
        ),
        (
            "a name with a space",
            "open now".to_owned(),
            Some(refused("Catalog.Shape", place)),
        ),
        (
            "an empty name",
            "today..open".to_owned(),
            Some(refused("Catalog.Shape", place)),
        ),
    ] {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["types"][0]["answer"][0]["values"]["open"]["path"] = json!(path);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}

#[test]
fn kind_or_value_holds_the_members_of_its_form() {
    let kinds = [
        ("pattern", json!({ "is": "pattern" }), "pattern"),
        ("choice", json!({ "is": "choice" }), "values"),
        ("integer", json!({ "is": "integer", "max": 9 }), "min"),
        ("integer", json!({ "is": "integer", "min": 1 }), "max"),
    ];
    let start = json!({ "start": { "path": "start", "as": "text" } });
    let text = json!({ "en": "from {start}" });
    let values = [
        ("name", json!({ "as": "name" }), "table"),
        ("group", json!({ "as": "group", "values": start }), "text"),
        ("group", json!({ "as": "group", "text": text }), "values"),
        ("text", json!({ "as": "text", "table": "names" }), "table"),
        ("flag", json!({ "as": "flag", "table": "names" }), "table"),
        ("words", json!({ "as": "words", "before": "." }), "before"),
        (
            "name",
            json!({ "as": "name", "table": "names", "unit": "no" }),
            "unit",
        ),
        ("list", json!({ "as": "list", "unit": "no" }), "unit"),
        (
            "group",
            json!({ "as": "group", "text": text, "values": start, "unit": "no" }),
            "unit",
        ),
    ];

    for (form, mut kind, member) in kinds {
        let catalog = minimal_catalog_with(|catalog| {
            kind["hint"] = json!({ "en": "A room" });
            catalog["kinds"]["room"] = kind;
        })
        .expect("the minimal catalog is JSON");
        let place = format!("/kinds/room/{member}");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", &place)),
            "{member} of the kind {form}"
        );
    }
    for (format, mut value, member) in values {
        let catalog = minimal_catalog_with(|catalog| {
            value["path"] = json!("open");
            catalog["tables"] = json!({ "names": { "central": { "en": "Central" } } });
            catalog["types"][0]["answer"][0]["values"]["open"] = value;
        })
        .expect("the minimal catalog is JSON");
        let place = format!("/types/0/answer/0/values/open/{member}");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", &place)),
            "{member} of the value {format}"
        );
    }
}

#[test]
fn member_with_a_value_the_format_does_not_list_is_refused() {
    let cases: [(&str, Edit, &str); 5] = [
        (
            "an unknown is",
            |catalog| {
                catalog["kinds"]["day"] = json!({ "is": "date", "hint": { "en": "A day" } });
            },
            "/kinds/day/is",
        ),
        (
            "an unknown in",
            |catalog| {
                append_query_input(catalog, "nearby", "branch");
                catalog["types"][0]["inputs"][1]["send"]["in"] = json!("header");
            },
            "/types/0/inputs/1/send/in",
        ),
        (
            "an unknown from",
            |catalog| {
                let block = &mut catalog["types"][0]["answer"][0];
                block["rows"] = json!("days");
                block["from"] = json!("middle");
            },
            "/types/0/answer/0/from",
        ),
        (
            "an at of two characters",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": "[a-z.]+", "hint": { "en": "A floor and a room" }
                });
                append_query_input(catalog, "floor", "room");
                catalog["types"][0]["inputs"][1]["send"]["split"] =
                    json!({ "at": "..", "rest": "room" });
            },
            "/types/0/inputs/1/send/split/at",
        ),
        (
            "an empty list of one language",
            |catalog| catalog["types"][0]["keywords"]["en"] = json!([]),
            "/types/0/keywords/en",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn malformed_path_is_refused_wherever_a_path_stands() {
    let cases: [(&str, Edit, &str); 4] = [
        (
            "else",
            |catalog| {
                catalog["types"][0]["answer"][0]["values"]["open"]["else"] = json!("open now");
            },
            "/types/0/answer/0/values/open/else",
        ),
        (
            "rows",
            |catalog| catalog["types"][0]["answer"][0]["rows"] = json!("open days"),
            "/types/0/answer/0/rows",
        ),
        (
            "if_present",
            |catalog| catalog["types"][0]["answer"][0]["if_present"] = json!("open now"),
            "/types/0/answer/0/if_present",
        ),
        (
            "the path of a refusal rule",
            |catalog| {
                catalog["kinds"]["distance"] =
                    json!({ "is": "decimal", "hint": { "en": "A distance" } });
                append_query_input(catalog, "distance", "distance");
                catalog["types"][0]["refusals"] = json!([{
                    "over": { "path": "the distance", "input": "distance" },
                    "answer": [{ "text": { "en": "The branch is too far" } }]
                }]);
            },
            "/types/0/refusals/0/over/path",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn highest_max_items_and_max_are_accepted() {
    let cases: [(&str, Edit); 2] = [
        ("max_items of 1,000", |catalog| {
            append_query_input(catalog, "nearby", "branch");
            catalog["types"][0]["inputs"][1]["max_items"] = json!(1_000);
        }),
        ("max of 9007199254740991", |catalog| {
            catalog["kinds"]["hour"] = json!({
                "is": "integer", "min": 0, "max": 9_007_199_254_740_991_u64,
                "hint": { "en": "An hour" }
            });
        }),
    ];

    for (case, edit) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(refusal(&catalog), None, "{case}");
    }
}

#[test]
fn empty_scopes_or_empty_list_of_a_question_type_is_refused() {
    let cases: [(&str, Edit, &str); 4] = [
        ("scopes", |catalog| catalog["scopes"] = json!([]), "/scopes"),
        (
            "the profiles of a type",
            |catalog| catalog["types"][0]["profiles"] = json!([]),
            "/types/0/profiles",
        ),
        (
            "the refusals of a type",
            |catalog| catalog["types"][0]["refusals"] = json!([]),
            "/types/0/refusals",
        ),
        (
            "the answer of a refusal rule",
            |catalog| {
                catalog["kinds"]["distance"] =
                    json!({ "is": "decimal", "hint": { "en": "A distance" } });
                append_query_input(catalog, "distance", "distance");
                catalog["types"][0]["refusals"] = json!([{
                    "over": { "path": "distance", "input": "distance" }, "answer": []
                }]);
            },
            "/types/0/refusals/0/answer",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}
