// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Words with a letter": each keyword, example question, mark and word of `not_beside` holds
//! a letter of any script, in every schema that has it.

use serde_json::json;

use crate::minimal_catalog::minimal_catalog_with;
use crate::{refusal, refused};

/// The lists of words of a catalog, each with a schema that has it.
const LISTS_OF_WORDS: [(u64, &str); 8] = [
    (1, "/types/0/keywords"),
    (2, "/types/0/keywords"),
    (1, "/scopes/0/keywords"),
    (2, "/scopes/0/keywords"),
    (1, "/types/0/examples"),
    (2, "/types/0/examples"),
    (2, "/types/0/inputs/0/marks"),
    (2, "/types/0/inputs/0/not_beside"),
];

/// The minimal catalog in `schema`, with a scope and, in schema 2, both aids of words, whose list at
/// `place` holds `word` after another word.
fn catalog_with_word(schema: u64, place: &str, word: &str) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(schema);
        catalog["scopes"] = json!([
            { "id": "coast", "title": { "en": "The coast" }, "keywords": { "en": ["coast"] } }
        ]);
        if schema == 2 {
            catalog["types"][0]["inputs"][0]["marks"] = json!({ "en": ["branch"] });
            catalog["types"][0]["inputs"][0]["not_beside"] = json!({ "en": ["metres"] });
        }
        if let Some(words) = catalog.pointer_mut(place) {
            *words = json!({ "en": ["desk", word] });
        }
    })
}

#[test]
fn word_with_no_letter_is_refused() {
    for word in ["100", "½", "-"] {
        for (schema, place) in LISTS_OF_WORDS {
            let catalog =
                catalog_with_word(schema, place, word).expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog),
                Some(refused("Catalog.Text", &format!("{place}/en/1"))),
                "{word} in {place}, in schema {schema}"
            );
        }
    }
}

#[test]
fn word_with_a_letter_is_accepted() {
    for word in ["form 27", "24h", "年", "kg"] {
        for (schema, place) in LISTS_OF_WORDS {
            let catalog =
                catalog_with_word(schema, place, word).expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog),
                None,
                "{word} in {place}, in schema {schema}"
            );
        }
    }
}
