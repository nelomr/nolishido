// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "No value hides a character".

use serde_json::{Value, json};

use crate::built_engine::{SECRET_WORD, sample_engine};
use crate::sample_pack::{BOOK_SEARCH, sample_pack, sample_pack_with};
use crate::shown_plan::{refused_for, verdict};

#[test]
fn value_with_a_character_that_is_not_seen() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let verdicts = ["a\u{200B}b", "a\u{A0}b", "a\nb", "a b"]
        .map(|note| verdict(&engine, &pack, "book-search", &[("note", note)]));

    assert_eq!(
        verdicts,
        [
            refused_for("Input.Hidden", "note"),
            refused_for("Input.Hidden", "note"),
            refused_for("Input.Hidden", "note"),
            Ok(()),
        ]
    );
}

/// Adds to `book-search`, after its other inputs, one named `other` that takes any text.
fn add_another_note(manifest: &mut Value) {
    if let Some(inputs) = manifest["catalog"]["types"][BOOK_SEARCH]["inputs"].as_array_mut() {
        inputs.push(json!({
            "name": "other",
            "kind": "note",
            "required": false,
            "description": { "en": "Another word for the desk" },
            "send": { "in": "query", "name": "other" },
        }));
    }
}

#[test]
fn first_input_that_is_refused() {
    let pack = sample_pack_with(add_another_note).expect("the pack with one more input loads");
    let engine = sample_engine();
    let hidden = "a\u{200B}b";

    let verdicts = [(hidden, SECRET_WORD), (SECRET_WORD, hidden)].map(|(note, other)| {
        verdict(
            &engine,
            &pack,
            "book-search",
            &[("note", note), ("other", other)],
        )
    });

    assert_eq!(
        verdicts,
        [
            refused_for("Input.Hidden", "note"),
            refused_for("Input.Secret", "note"),
        ]
    );
}
