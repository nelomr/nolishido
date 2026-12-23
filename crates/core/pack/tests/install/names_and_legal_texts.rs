// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Name of a pack is safe to show" and "Legal text is safe to show": the texts of
//! `identity.name` and `disclaimer.text`; each pack is signed by the sample publisher and listed in the
//! valid chain.

use std::error::Error;

use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::installed;

/// The code of the refusal when the sample pack of the name `name` is installed; `Ok` when it is accepted.
/// The outer error is a fixture failure.
fn installed_named(name: &str) -> Result<Result<(), String>, Box<dyn Error>> {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("identity".to_owned(), json!({ "name": { "en": name } }));
    })?;
    Ok(installed(&envelope)?)
}

/// The code of the refusal when the sample pack of the legal text `text` is installed; `Ok` when it is
/// accepted. The outer error is a fixture failure.
fn installed_with_legal_text(text: &str) -> Result<Result<(), String>, Box<dyn Error>> {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("disclaimer".to_owned(), json!({ "text": { "en": text } }));
    })?;
    Ok(installed(&envelope)?)
}

#[test]
fn unsafe_name_is_refused() {
    let too_long = "a".repeat(101);
    let names = [
        ("a word with U+200D", "Sam\u{200D}ple"),
        ("a word with U+3164", "Sam\u{3164}ple"),
        ("a word with U+202E", "Sam\u{202E}ple"),
        ("two words with a line feed", "Sample\npack"),
        ("two words with U+00A0", "Sample\u{A0}pack"),
        ("a word with an opening brace", "Sam{ple"),
        ("three full stops", "..."),
        ("101 letters", too_long.as_str()),
    ];

    let results = names.map(|(case, name)| {
        let install = installed_named(name).expect("the valid chain lists the pack");
        (case, install)
    });

    assert_eq!(
        results,
        names.map(|(case, _)| (case, Err("Member.Name".to_owned())))
    );
}

#[test]
fn longest_name_is_accepted() {
    // 100 characters: a letter of two bytes, a space and 98 letters.
    let name = format!("é {}", "a".repeat(98));

    let install = installed_named(&name).expect("the valid chain lists the pack");

    assert_eq!(install, Ok(()));
}

#[test]
fn unsafe_legal_text_is_refused() {
    let too_long = "a".repeat(20_001);
    let texts = [
        ("a word with U+200D", "Sam\u{200D}ple"),
        ("two words with a carriage return", "Sample\rdisclaimer"),
        ("two words with U+00A0", "Sample\u{A0}disclaimer"),
        ("a word with U+202E", "Sam\u{202E}ple"),
        ("a word with a closing brace", "Sam}ple"),
        ("three full stops", "..."),
        ("20,001 letters", too_long.as_str()),
    ];

    let results = texts.map(|(case, text)| {
        let install = installed_with_legal_text(text).expect("the valid chain lists the pack");
        (case, install)
    });

    assert_eq!(
        results,
        texts.map(|(case, _)| (case, Err("Member.Disclaimer".to_owned())))
    );
}

#[test]
fn longest_legal_text_is_accepted() {
    // 20,000 characters: 73 paragraphs of 272 letters of two bytes, and 72 empty lines between them.
    let text = vec!["é".repeat(272); 73].join("\n\n");

    let install = installed_with_legal_text(&text).expect("the valid chain lists the pack");

    assert_eq!(install, Ok(()));
}
