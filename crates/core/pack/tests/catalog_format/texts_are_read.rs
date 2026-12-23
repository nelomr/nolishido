// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Texts of a checked catalog can be read": each text that names or describes something is
//! read in a declared language, as it was written, and the catalog says which language an asked one gives.
//! What is read is compared as JSON.

use nolishido_pack::{Catalog, Profile, QuestionType, Scope, Topic, parse_catalog};
use serde_json::{Value, json};

use crate::minimal_catalog::{append_query_input, declare_languages, minimal_catalog_with};

/// Gives the minimal catalog the languages `pt-BR` and `en`, a scope, a second input of another kind, and
/// other texts in each language.
fn write_other_texts_in_two_languages(catalog: &mut Value) {
    append_query_input(catalog, "day", "date");
    declare_languages(catalog, &["pt-BR", "en"]);
    catalog["kinds"]["branch"]["hint"] =
        json!({ "pt-BR": "O nome de uma unidade", "en": "The name of a branch" });
    catalog["kinds"]["date"] = json!({
        "is": "pattern",
        "pattern": "[0-9]{4}-[0-9]{2}-[0-9]{2}",
        "hint": { "pt-BR": "Uma data", "en": "A date" }
    });
    catalog["scopes"] = json!([{
        "id": "west",
        "title": { "pt-BR": "Oeste", "en": "West" },
        "keywords": { "pt-BR": ["oeste"], "en": ["west"] }
    }]);
    catalog["topics"][0]["title"] = json!({ "pt-BR": "Horários", "en": "Opening hours" });
    catalog["profiles"][0]["title"] = json!({ "pt-BR": "Visitante", "en": "Visitor" });
    catalog["profiles"][0]["description"] =
        json!({ "pt-BR": "Quem visita uma unidade", "en": "Someone who visits a branch" });
    let question_type = &mut catalog["types"][0];
    question_type["scope"] = json!("west");
    question_type["title"] =
        json!({ "pt-BR": "Horário de uma unidade", "en": "Opening hours of a branch" });
    question_type["examples"] = json!({
        "pt-BR": ["A unidade central está aberta?", "A unidade norte abre hoje?"],
        "en": ["Is the central branch open now?", "Does the north branch open today?"]
    });
    question_type["inputs"][0]["description"] =
        json!({ "pt-BR": "A unidade procurada", "en": "The branch to look up" });
    question_type["inputs"][1]["description"] =
        json!({ "pt-BR": "O dia procurado", "en": "The day to look up" });
}

/// The catalog of [`write_other_texts_in_two_languages`], or its refusal.
fn catalog_in_two_languages() -> Result<Catalog, Box<dyn std::error::Error>> {
    let written = minimal_catalog_with(write_other_texts_in_two_languages)?;
    Ok(parse_catalog(written.as_bytes())?)
}

/// Every text of `catalog` in `language`.
fn texts_in(catalog: &Catalog, language: &str) -> Value {
    json!({
        "scopes": catalog
            .scopes()
            .map(|scope: &Scope| scope.title(language))
            .collect::<Vec<_>>(),
        "topics": catalog
            .topics()
            .map(|topic: &Topic| topic.title(language))
            .collect::<Vec<_>>(),
        "profiles": catalog
            .profiles()
            .map(|profile: &Profile| (profile.title(language), profile.description(language)))
            .collect::<Vec<_>>(),
        "types": catalog
            .question_types()
            .map(|question_type| type_texts_in(catalog, question_type, language))
            .collect::<Vec<_>>(),
    })
}

fn type_texts_in(catalog: &Catalog, question_type: &QuestionType, language: &str) -> Value {
    json!({
        "title": question_type.title(language),
        "examples": question_type.examples(language),
        "inputs": question_type
            .inputs()
            .map(|input| (input.description(language), catalog.hint(input, language)))
            .collect::<Vec<_>>(),
    })
}

#[test]
fn texts_are_read_as_they_were_written() {
    let catalog = catalog_in_two_languages().expect("the catalog is accepted");
    let no_text = json!({
        "scopes": [null],
        "topics": [null],
        "profiles": [[null, null]],
        "types": [{ "title": null, "examples": null, "inputs": [[null, null], [null, null]] }]
    });

    assert_eq!(
        // `EN` is not spelled as the catalog spells its language.
        ["en", "pt-BR", "fr", "EN"].map(|language| texts_in(&catalog, language)),
        [
            json!({
                "scopes": ["West"],
                "topics": ["Opening hours"],
                "profiles": [["Visitor", "Someone who visits a branch"]],
                "types": [{
                    "title": "Opening hours of a branch",
                    "examples": [
                        "Is the central branch open now?", "Does the north branch open today?"
                    ],
                    "inputs": [
                        ["The branch to look up", "The name of a branch"],
                        ["The day to look up", "A date"]
                    ]
                }]
            }),
            json!({
                "scopes": ["Oeste"],
                "topics": ["Horários"],
                "profiles": [["Visitante", "Quem visita uma unidade"]],
                "types": [{
                    "title": "Horário de uma unidade",
                    "examples": [
                        "A unidade central está aberta?", "A unidade norte abre hoje?"
                    ],
                    "inputs": [
                        ["A unidade procurada", "O nome de uma unidade"],
                        ["O dia procurado", "Uma data"]
                    ]
                }]
            }),
            no_text.clone(),
            no_text,
        ]
    );
}

#[test]
fn language_to_read_in() {
    let catalog = catalog_in_two_languages().expect("the catalog is accepted");

    assert_eq!(
        ["EN", "pt-br", "fr"].map(|asked| catalog.language(asked)),
        ["en", "pt-BR", "pt-BR"]
    );
}
