// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Language of an answer": an answer is in the language asked for when the catalog declares
//! it, else in the first one it declares, and says which.

use serde_json::{Value, json};

use crate::minimal_catalog::declare_languages;
use crate::rendered_answers::{answer_in, catalog_with, text_lines};

/// Declares `languages`, which are `en` and `pt-BR` in any order, and gives the answer other words in
/// each.
fn declare_english_and_portuguese(catalog: &mut Value, languages: &[&str]) {
    declare_languages(catalog, languages);
    catalog["words"]["yes"] = json!({ "en": "yes", "pt-BR": "sim" });
    catalog["types"][0]["answer"][0]["text"] =
        json!({ "en": "Open now: {open}", "pt-BR": "Aberta agora: {open}" });
}

#[test]
fn language_the_catalog_does_not_declare() {
    let catalog = catalog_with(|catalog| declare_english_and_portuguese(catalog, &["pt-BR", "en"]))
        .expect("the catalog is accepted");

    assert_eq!(
        ["fr", "pt", ""].map(|language| answer_in(&catalog, language, r#"{ "open": true }"#)),
        ["pt-BR", "pt-BR", "pt-BR"]
            .map(|language| Ok((language.to_owned(), text_lines(&["Aberta agora: sim"]))))
    );
}

#[test]
fn declared_language_in_another_spelling() {
    let catalog = catalog_with(|catalog| declare_english_and_portuguese(catalog, &["en", "pt-BR"]))
        .expect("the catalog is accepted");

    assert_eq!(
        answer_in(&catalog, "PT-br", r#"{ "open": true }"#),
        Ok(("pt-BR".to_owned(), text_lines(&["Aberta agora: sim"])))
    );
}
