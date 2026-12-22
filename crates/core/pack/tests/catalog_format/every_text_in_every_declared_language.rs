// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Every text in every declared language": the declared languages are distinct tags, and
//! every text holds exactly them.

use serde_json::{Value, json};

use crate::minimal_catalog::{Edit, declare_languages, minimal_catalog_with};
use crate::rendered_answers::{answer_in, catalog_with, text_lines};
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

/// Declares French after English, with an answer that prints every fixed word, a unit and a table text,
/// each in its own words.
fn add_french(catalog: &mut Value) {
    declare_languages(catalog, &["en", "fr"]);
    catalog["words"] = json!({
        "yes": { "en": "yes", "fr": "oui" },
        "no": { "en": "no", "fr": "non" },
        "none": { "en": "none", "fr": "aucun" },
        "not_available": { "en": "not available", "fr": "non disponible" },
        "list_separator": { "en": ", ", "fr": " ; " },
        "walk": { "en": " minutes on foot", "fr": " minutes à pied" }
    });
    catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk", "fr": "Accueil" } } });
    catalog["types"][0]["answer"] = json!([
        {
            "text": { "en": "Open now: {open}, lift: {lift}", "fr": "Ouvert : {open}, ascenseur : {lift}" },
            "values": {
                "open": { "path": "open", "as": "flag" },
                "lift": { "path": "lift", "as": "flag" }
            }
        },
        {
            "text": { "en": "Desks: {desks}", "fr": "Guichets : {desks}" },
            "values": { "desks": { "path": "desks", "as": "list", "table": "desks" } }
        },
        {
            "text": { "en": "Station: {walk}, floor: {floor}", "fr": "Gare : {walk}, étage : {floor}" },
            "values": {
                "walk": { "path": "walk", "as": "text", "unit": "walk" },
                "floor": { "path": "floor", "as": "text" }
            }
        },
        {
            "rows": "events",
            "text": { "en": "Event: {event}", "fr": "Événement : {event}" },
            "values": { "event": { "path": ".", "as": "text" } }
        }
    ]);
}

#[test]
fn second_language_is_only_added_data() {
    let catalog = catalog_with(add_french).expect("the catalog is accepted");
    let response =
        r#"{ "open": true, "lift": false, "desks": ["B1", "B2"], "walk": 5, "events": [] }"#;

    assert_eq!(
        ["en", "fr"].map(|language| answer_in(&catalog, language, response)),
        [
            Ok((
                "en".to_owned(),
                text_lines(&[
                    "Open now: yes, lift: no",
                    "Desks: Main desk, B2",
                    "Station: 5 minutes on foot, floor: not available",
                    "none",
                ])
            )),
            Ok((
                "fr".to_owned(),
                text_lines(&[
                    "Ouvert : oui, ascenseur : non",
                    "Guichets : Accueil ; B2",
                    "Gare : 5 minutes à pied, étage : non disponible",
                    "aucun",
                ])
            )),
        ]
    );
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
