// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Invisible characters" and "Texts safe to show": every text has 1 to 1,000 characters, none
//! of them invisible and no white space but U+0020, and only a template holds braces.

use std::collections::HashSet;

use regex::Regex;
use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, append, minimal_catalog_with};
use crate::{refusal, refused};

/// The characters whose `Indic_Syllabic_Category` is `Invisible_Stacker` in Unicode 17.0, a property that
/// `regex` lacks.
const INVISIBLE_STACKERS: [char; 14] = [
    '\u{1039}',
    '\u{17D2}',
    '\u{1A60}',
    '\u{1BAB}',
    '\u{AAF6}',
    '\u{10A3F}',
    '\u{11133}',
    '\u{113D0}',
    '\u{1193E}',
    '\u{11A47}',
    '\u{11A99}',
    '\u{11D45}',
    '\u{11D97}',
    '\u{11F42}',
];

/// The character whose `Indic_Syllabic_Category` is `Number_Joiner` in Unicode 17.0, a property that `regex`
/// lacks.
const NUMBER_JOINER: char = '\u{1107F}';

/// The invisible characters that the requirement names one by one.
const NAMED_INVISIBLE_CHARACTERS: [char; 9] = [
    '\u{2800}',
    '\u{2D7F}',
    '\u{FFFC}',
    '\u{13440}',
    '\u{13441}',
    '\u{13442}',
    '\u{16FE4}',
    '\u{1BC9D}',
    '\u{1D159}',
];

/// An invisible character in each kind of text of a catalog, with the place of its refusal.
const KINDS_OF_TEXT: [(&str, Edit, &str); 8] = [
    (
        "a title",
        |catalog| catalog["types"][0]["title"]["en"] = json!("Opening\u{200D}hours"),
        "/types/0/title/en",
    ),
    (
        "the text of a template",
        |catalog| {
            catalog["types"][0]["answer"][0]["text"]["en"] = json!("Open\u{200D}now: {open}");
        },
        "/types/0/answer/0/text/en",
    ),
    (
        "a keyword",
        |catalog| catalog["types"][0]["keywords"]["en"][0] = json!("opening\u{200D}hours"),
        "/types/0/keywords/en/0",
    ),
    (
        "an alias name",
        |catalog| {
            catalog["kinds"]["branch"]["aliases"] = json!({ "River\u{200D}side": "central" });
        },
        "/kinds/branch/aliases",
    ),
    (
        "a choice",
        |catalog| {
            append(
                &mut catalog["kinds"]["branch"]["values"],
                json!("river\u{FE0F}side"),
            );
        },
        "/kinds/branch/values/2",
    ),
    (
        "an alias target",
        |catalog| {
            catalog["kinds"]["room"] =
                room_with("aliases", &json!({ "Top room": "at\u{FE0F}tic" }));
        },
        "/kinds/room/aliases/Top room",
    ),
    (
        "an example",
        |catalog| {
            catalog["kinds"]["room"] = room_with("example", &json!("at\u{FE0F}tic"));
        },
        "/kinds/room/example",
    ),
    (
        "a table key",
        |catalog| {
            catalog["tables"] =
                json!({ "states": { "part\u{FE0F}ly_open": { "en": "Partly open" } } });
        },
        "/tables/states",
    ),
];

/// A kind that takes the name of a room, any text with no white space, with `member` as `value`.
fn room_with(member: &str, value: &Value) -> Value {
    json!({
        "is": "pattern", "pattern": r"\S+", "hint": { "en": "The name of a room" }, member: value
    })
}

#[test]
fn text_with_a_hidden_character_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a line break in a title",
            |catalog| catalog["types"][0]["title"]["en"] = json!("Opening hours\nof a branch"),
            "/types/0/title/en",
        ),
        (
            "a bidirectional override in an alias name",
            |catalog| {
                catalog["kinds"]["branch"]["aliases"] = json!({ "Main\u{202E} branch": "central" });
            },
            "/kinds/branch/aliases",
        ),
        (
            "a bidirectional override in a table key",
            |catalog| {
                catalog["tables"] =
                    json!({ "states": { "part\u{202E}ly_open": { "en": "Partly open" } } });
            },
            "/tables/states",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Text", place)),
            "{case}"
        );
    }
}

#[test]
fn every_invisible_character_and_every_other_white_space_is_refused() {
    let every_character = String::from_iter('\0'..=char::MAX);
    let refused_by_property: HashSet<char> = Regex::new(
        r"[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}\p{White_Space}--\x20]",
    )
    .expect("the reference pattern compiles")
    .find_iter(&every_character)
    .flat_map(|found| found.as_str().chars())
    .collect();
    let (refused_characters, others): (Vec<char>, Vec<char>) =
        every_character.chars().partition(|character| {
            refused_by_property.contains(character)
                || INVISIBLE_STACKERS.contains(character)
                || *character == NUMBER_JOINER
                || NAMED_INVISIBLE_CHARACTERS.contains(character)
        });
    let accepted_characters: Vec<char> = others
        .into_iter()
        .filter(|character| !matches!(character, '{' | '}'))
        .collect();
    let topics: Vec<Value> = accepted_characters
        .chunks(1_000)
        .enumerate()
        .map(|(index, title)| {
            json!({ "id": format!("topic-{index}"), "title": { "en": String::from_iter(title) } })
        })
        .collect();

    for character in refused_characters {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["topics"][0]["title"]["en"] = json!(character);
        })
        .expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Text", "/topics/0/title/en")),
            "U+{:04X}",
            u32::from(character)
        );
    }
    for listed_topics in topics.chunks(1_000) {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["types"][0]["topic"] = listed_topics[0]["id"].clone();
            catalog["topics"] = json!(listed_topics);
        })
        .expect("the minimal catalog is JSON");
        assert_eq!(refusal(&catalog), None, "titles with every other character");
    }
}

#[test]
fn no_kind_of_text_is_an_exception() {
    for schema in [1, 2, 3] {
        for (kind_of_text, edit, place) in KINDS_OF_TEXT {
            let catalog = minimal_catalog_with(|catalog| {
                catalog["catalog_schema"] = json!(schema);
                edit(catalog);
            })
            .expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog),
                Some(refused("Catalog.Text", place)),
                "{kind_of_text} in schema {schema}"
            );
        }
    }
}

#[test]
fn text_outside_its_length_is_refused() {
    // `é` takes two bytes, so a length in bytes gives other verdicts.
    for (length, expected) in [
        (0, Some(refused("Catalog.Text", "/types/0/title/en"))),
        (1_000, None),
        (1_001, Some(refused("Catalog.Text", "/types/0/title/en"))),
    ] {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["types"][0]["title"]["en"] = json!("é".repeat(length));
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            expected,
            "a title of {length} characters"
        );
    }
}

#[test]
fn stray_brace_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["text"]["en"] = json!("Open now: {open} {");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Text", "/types/0/answer/0/text/en"))
    );
}

#[test]
fn brace_of_no_placeholder_is_refused() {
    for text in ["Open now: {open}}", "Open now: {open} {1st}"] {
        let catalog = minimal_catalog_with(|catalog| {
            catalog["types"][0]["answer"][0]["text"]["en"] = json!(text);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Text", "/types/0/answer/0/text/en")),
            "{text}"
        );
    }
}

#[test]
fn plain_text_example_and_alias_target_are_safe() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a brace in a plain text",
            |catalog| catalog["types"][0]["title"]["en"] = json!("Opening hours of {branch}"),
            "/types/0/title/en",
        ),
        (
            "a bidirectional override in an example",
            |catalog| {
                catalog["kinds"]["room"] = room_with("example", &json!("at\u{202E}tic"));
            },
            "/kinds/room/example",
        ),
        (
            "a bidirectional override in an alias target",
            |catalog| {
                catalog["kinds"]["room"] =
                    room_with("aliases", &json!({ "Top room": "at\u{202E}tic" }));
            },
            "/kinds/room/aliases/Top room",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Text", place)),
            "{case}"
        );
    }
}
