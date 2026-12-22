// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Every text in every declared language": the declared languages are distinct tags, and
//! every text holds exactly them.

use nolishido_pack::{RowsFrom, parse_catalog};
use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, declare_languages, minimal_catalog_with};
use crate::rendered_answers::text_lines;
use crate::sample_previews::{sample_catalog_with, sample_previews};
use crate::seen_line::{SeenLine, seen_lines};
use crate::{refusal, refused};

#[test]
fn repeated_or_malformed_tag_is_refused() {
    // Every text holds the declared tags, so the list is the only fault.
    for (languages, place) in [
        (["pt-BR", "pt-br"].as_slice(), "/languages/1"),
        (["english"].as_slice(), "/languages/0"),
        ([].as_slice(), "/languages"),
    ] {
        let catalog = minimal_catalog_with(|catalog| declare_languages(catalog, languages))
            .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Language", place)),
            "languages {languages:?}"
        );
    }
    for (tag, expected) in [
        ("en-abcdefgh-abcdefgh-abcdefgh-abcde", None),
        (
            "en-abcdefgh-abcdefgh-abcdefgh-abcdef",
            Some(refused("Catalog.Language", "/languages/0")),
        ),
    ] {
        let catalog = minimal_catalog_with(|catalog| declare_languages(catalog, &[tag]))
            .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            expected,
            "tag of {} characters",
            tag.len()
        );
    }
}

#[test]
fn language_present_only_in_part_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        declare_languages(catalog, &["en", "fr"]);
        catalog["types"][0]["title"] = json!({ "en": "Opening hours of a branch" });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Language", "/types/0/title"))
    );
}

#[test]
fn undeclared_language_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["title"]["fr"] = json!("Heures d'ouverture");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Language", "/types/0/title"))
    );
}

/// Gives every text under `member`, which stands at `place`, a French one that begins with its place in
/// brackets.
fn add_marked_french(member: &mut Value, place: &str) {
    match member {
        Value::Object(members) => {
            if let Some(english) = members.get("en") {
                let french = marked(english, place);
                members.insert("fr".to_owned(), french);
            } else {
                for (name, inner) in members {
                    add_marked_french(inner, &format!("{place}/{name}"));
                }
            }
        }
        Value::Array(entries) => {
            for (index, entry) in entries.iter_mut().enumerate() {
                add_marked_french(entry, &format!("{place}/{index}"));
            }
        }
        _ => {}
    }
}

/// `english`, a text or a list of texts, with `place` in brackets before each text.
fn marked(english: &Value, place: &str) -> Value {
    match english {
        Value::String(text) => json!(format!("[{place}]{text}")),
        Value::Array(texts) => texts.iter().map(|text| marked(text, place)).collect(),
        other => other.clone(),
    }
}

/// The lines `before`, then the entry that says ten of eleven rows were shown `from` one end, then the
/// lines `after`.
fn with_rows_left_out(before: &[&str], from: RowsFrom, after: &[&str]) -> Vec<SeenLine> {
    let entry = SeenLine::RowsLeftOut {
        shown: 10,
        total: 11,
        from,
    };
    text_lines(before)
        .into_iter()
        .chain([entry])
        .chain(text_lines(after))
        .collect()
}

/// The French lines of the answers that show all their rows, in the order of the cases.
fn french_lines_of_a_few_rows() -> [Vec<SeenLine>; 6] {
    [
        text_lines(&[
            "[/types/0/answer/0/text]Ada Reed has 2 books on loan",
            "- [/types/0/answer/1/text]Dune until 2030-02-01, [/tables/states/on_loan]On loan",
            "- [/types/0/answer/1/text]Emma until 2030-02-08, due soon",
            "[/types/0/answer/2/text]Penalty of Ada Reed: [/types/0/answer/2/values/penalty/text]2.50 since 2030-01-02",
        ]),
        text_lines(&["[/types/0/refusals/0/answer/0/text]Your balance of 7.50 is over your limit"]),
        text_lines(&[
            "- [/types/1/answer/0/text]Story hour on 2030-01-20, rooms: [/tables/rooms/A1]Reading room[/words/list_separator], Garden[/words/list_separator], [/words/not_available]not available",
            "- [/types/1/answer/0/text]Book club on 2030-01-27, rooms: [/words/none]none",
        ]),
        text_lines(&["[/types/1/answer/0/unavailable]The events cannot be listed"]),
        text_lines(&[
            "[/types/2/answer/0/text]State: [/tables/states/on_shelf]On the shelf",
            "[/types/2/answer/1/text]Loan period: 21[/words/days] days",
            "[/types/2/answer/2/text]Reservable: [/words/no]no",
        ]),
        text_lines(&[
            "[/types/2/answer/0/text]State: [/words/not_available]not available",
            "[/types/2/answer/1/text]Loan period: [/words/unlimited]no limit",
            "[/types/2/answer/2/text]Reservable: [/words/yes]yes",
        ]),
    ]
}

/// The French lines of the answers that leave a row out, in the order of the cases.
fn french_lines_of_eleven_rows() -> [Vec<SeenLine>; 2] {
    [
        with_rows_left_out(
            &[
                "[/types/0/answer/0/text]Ada Reed has 11 books on loan",
                "- [/types/0/answer/1/text]B02 until 2030-03-02, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B03 until 2030-03-03, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B04 until 2030-03-04, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B05 until 2030-03-05, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B06 until 2030-03-06, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B07 until 2030-03-07, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B08 until 2030-03-08, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B09 until 2030-03-09, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B10 until 2030-03-10, [/tables/states/on_loan]On loan",
                "- [/types/0/answer/1/text]B11 until 2030-03-11, [/tables/states/on_loan]On loan",
            ],
            RowsFrom::End,
            &["[/types/0/answer/2/text]Penalty of Ada Reed: [/words/none]none"],
        ),
        with_rows_left_out(
            &[
                "- [/types/1/answer/0/text]Talk 01 on 2030-02-01, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 02 on 2030-02-02, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 03 on 2030-02-03, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 04 on 2030-02-04, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 05 on 2030-02-05, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 06 on 2030-02-06, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 07 on 2030-02-07, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 08 on 2030-02-08, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 09 on 2030-02-09, rooms: Garden",
                "- [/types/1/answer/0/text]Talk 10 on 2030-02-10, rooms: Garden",
            ],
            RowsFrom::Start,
            &[],
        ),
    ]
}

#[test]
fn second_language_is_only_added_data() {
    let catalog = sample_catalog_with(|catalog| {
        add_marked_french(catalog, "");
        catalog["languages"] = json!(["en", "fr"]);
    })
    .expect("the sample catalog is JSON");
    let catalog = parse_catalog(catalog.as_bytes()).expect("the catalog is accepted");
    let cases = sample_previews().expect("the previews are read").answers;

    let answers_in = |language: &str| -> Vec<_> {
        cases
            .iter()
            .map(|case| {
                case.rendered(&catalog, language)
                    .map(|answer| (answer.language, seen_lines(answer.lines)))
                    .map_err(|error| error.code())
            })
            .collect()
    };
    let english: Vec<_> = cases
        .iter()
        .map(|case| Ok(("en".to_owned(), case.lines())))
        .collect();
    let french: Vec<_> = french_lines_of_a_few_rows()
        .into_iter()
        .chain(french_lines_of_eleven_rows())
        .map(|lines| Ok(("fr".to_owned(), lines)))
        .collect();

    assert_eq!((answers_in("en"), answers_in("fr")), (english, french));
}

#[test]
fn undeclared_language_of_a_word_a_table_or_a_hint_is_refused() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "a word",
            |catalog| catalog["words"]["yes"]["fr"] = json!("oui"),
            "/words/yes",
        ),
        (
            "a table text",
            |catalog| {
                catalog["tables"] =
                    json!({ "states": { "open": { "en": "Open", "fr": "Ouvert" } } });
            },
            "/tables/states/open",
        ),
        (
            "the hint of a kind",
            |catalog| catalog["kinds"]["branch"]["hint"]["fr"] = json!("Le nom d'une agence"),
            "/kinds/branch/hint",
        ),
    ];

    for (case, edit, place) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Language", place)),
            "{case}"
        );
    }
}

#[test]
fn later_subtag_has_2_to_8_letters_or_digits() {
    for (tag, expected) in [
        ("en-a", Some(refused("Catalog.Language", "/languages/0"))),
        ("en-ab", None),
        ("en-abcdefg8", None),
        (
            "en-abcdefgh9",
            Some(refused("Catalog.Language", "/languages/0")),
        ),
        ("en-ab_c", Some(refused("Catalog.Language", "/languages/0"))),
    ] {
        let catalog = minimal_catalog_with(|catalog| declare_languages(catalog, &[tag]))
            .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{tag}");
    }
}

#[test]
fn first_subtag_has_2_or_3_letters() {
    for (tag, expected) in [
        ("e", Some(refused("Catalog.Language", "/languages/0"))),
        ("fil", None),
    ] {
        let catalog = minimal_catalog_with(|catalog| declare_languages(catalog, &[tag]))
            .expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{tag}");
    }
}
