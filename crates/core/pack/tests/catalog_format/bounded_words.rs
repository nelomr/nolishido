// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Bounded words": the keywords, the words of the reading aids and the alias names of a
//! catalog add up to at most 1,048,576 characters, in every schema.

use serde_json::{Value, json};

use crate::minimal_catalog::{append, minimal_catalog_with};
use crate::{refusal, refused};

/// The places of the words in schema 2 and how many words each holds: 2,048 of 512 characters, which are
/// 1,048,576.
pub const PLACES_IN_SCHEMA_2: [(&str, usize); 5] = [
    ("/scopes/0/keywords/en", 448),
    ("/types/0/keywords/en", 400),
    ("/types/0/inputs/0/marks/en", 400),
    ("/types/0/inputs/0/not_beside/en", 400),
    ("/kinds/branch/aliases", 400),
];

/// As `PLACES_IN_SCHEMA_2`, for schema 1, which has no reading aid.
const PLACES_IN_SCHEMA_1: [(&str, usize); 3] = [
    ("/scopes/0/keywords/en", 648),
    ("/types/0/keywords/en", 700),
    ("/kinds/branch/aliases", 700),
];

/// The word `index` of a place: 512 characters, 3 of the index and 509 of two bytes each.
fn word_of_512_characters(index: usize) -> String {
    format!("{index:03}{}", "é".repeat(509))
}

/// Adds `word` to `words`: a list, or the aliases of a kind, where it is the name of a branch.
fn add_word(words: &mut Value, word: String) {
    if let Value::Object(aliases) = words {
        aliases.insert(word, json!("central"));
    } else {
        append(words, json!(word));
    }
}

/// Makes the minimal catalog one of `schema` whose only words are those of `places`, and one of a single
/// character more in the place `longer`, when there is one.
pub fn hold_words(
    catalog: &mut Value,
    schema: u64,
    places: &[(&str, usize)],
    longer: Option<&str>,
) {
    catalog["catalog_schema"] = json!(schema);
    catalog["scopes"] = json!([
        { "id": "coast", "title": { "en": "The coast" }, "keywords": { "en": [] } }
    ]);
    catalog["kinds"]["branch"]["aliases"] = json!({});
    catalog["types"][0]["keywords"]["en"] = json!([]);
    if schema == 2 {
        catalog["types"][0]["inputs"][0]["marks"] = json!({ "en": [] });
        catalog["types"][0]["inputs"][0]["not_beside"] = json!({ "en": [] });
    }
    for (place, amount) in places {
        if let Some(words) = catalog.pointer_mut(place) {
            for index in 0..*amount {
                add_word(words, word_of_512_characters(index));
            }
            if longer == Some(*place) {
                add_word(words, "é".to_owned());
            }
        }
    }
}

#[test]
fn words_add_up_to_the_limit() {
    for (schema, places) in [
        (2, PLACES_IN_SCHEMA_2.as_slice()),
        (1, PLACES_IN_SCHEMA_1.as_slice()),
    ] {
        let at_the_limit =
            minimal_catalog_with(|catalog| hold_words(catalog, schema, places, None))
                .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&at_the_limit),
            None,
            "1,048,576 characters in schema {schema}"
        );

        for (longer, _) in places {
            let over_the_limit =
                minimal_catalog_with(|catalog| hold_words(catalog, schema, places, Some(longer)))
                    .expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&over_the_limit),
                Some(refused("Catalog.Limit", "")),
                "one character more in {longer}, in schema {schema}"
            );
        }
    }
}

#[test]
fn other_texts_are_no_words() {
    let catalog = minimal_catalog_with(|catalog| {
        hold_words(catalog, 2, &PLACES_IN_SCHEMA_2, None);
        append(
            &mut catalog["topics"],
            json!({ "id": "events", "title": { "en": "Events" } }),
        );
        append(
            &mut catalog["types"][0]["examples"]["en"],
            json!("When does the south branch open?"),
        );
        append(&mut catalog["kinds"]["branch"]["values"], json!("south"));
        catalog["kinds"]["branch"]["aliases"][word_of_512_characters(0)] = json!("south");
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}
