// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Safe texts": every text has 1 to 1,000 characters, none of them hidden but the two
//! joiners where people read them, and only a template holds braces.

use regex::Regex;
use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, append, minimal_catalog_with};
use crate::{refusal, refused};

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
fn every_hidden_character_but_two_is_refused() {
    let hidden = Regex::new(r"[\p{Cc}\p{Cf}\p{Zl}\p{Zp}&&[^\u{200C}\u{200D}]]")
        .expect("the reference pattern compiles");
    let (refused_characters, others): (Vec<char>, Vec<char>) = ('\0'..=char::MAX)
        .partition(|character| hidden.is_match(character.encode_utf8(&mut [0; 4])));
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
        assert_eq!(
            refusal(&catalog),
            None,
            "titles with every character that is not hidden"
        );
    }
}

#[test]
fn joiner_outside_a_text_for_people_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        append(
            &mut catalog["kinds"]["branch"]["values"],
            json!("river\u{200D}side"),
        );
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Text", "/kinds/branch/values/2"))
    );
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
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": r"\S+", "hint": { "en": "The name of a room" },
                    "example": "at\u{202E}tic"
                });
            },
            "/kinds/room/example",
        ),
        (
            "a bidirectional override in an alias target",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": r"\S+", "hint": { "en": "The name of a room" },
                    "aliases": { "Top room": "at\u{202E}tic" }
                });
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

#[test]
fn joiner_in_an_example_an_alias_target_or_a_table_key_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "an example",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": r"\S+", "hint": { "en": "The name of a room" },
                    "example": "river\u{200D}side"
                });
            },
            "/kinds/room/example",
        ),
        (
            "an alias target",
            |catalog| {
                catalog["kinds"]["room"] = json!({
                    "is": "pattern", "pattern": r"\S+", "hint": { "en": "The name of a room" },
                    "aliases": { "Top room": "river\u{200D}side" }
                });
            },
            "/kinds/room/aliases/Top room",
        ),
        (
            "a table key",
            |catalog| {
                catalog["tables"] =
                    json!({ "names": { "river\u{200D}side": { "en": "Riverside" } } });
            },
            "/tables/names",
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
