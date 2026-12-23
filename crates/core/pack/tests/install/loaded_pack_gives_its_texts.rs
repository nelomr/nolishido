// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Name, legal text and modules of a loaded pack": a loaded pack gives its name and its legal
//! text in each language that its catalog declares, as they were written, and the ids of the modules it
//! requires, each once.

use std::collections::BTreeSet;
use std::error::Error;

use nolishido_pack::{VerifiedPack, verify_pack};
use nolishido_trust::{AwsLcSha256, ModuleId};
use serde_json::{Value, json};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::{listed_publisher_keys, load, load_request, sample_record};
use crate::signed_envelope::with_fake_algorithms;

/// Two paragraphs, the second of two lines.
const LEGAL_TEXT: &str = "A sample legal text.\n\nIts second paragraph\nhas two lines.";

/// Loads `envelope` with its own record, `modules` built in.
fn loaded_with_modules(envelope: &str, modules: &[&str]) -> Result<VerifiedPack, Box<dyn Error>> {
    let record = sample_record(envelope)?;
    let keys = listed_publisher_keys()?;
    let built_in_modules: BTreeSet<ModuleId> = modules
        .iter()
        .map(|module| ModuleId::new((*module).to_owned()))
        .collect();
    let request = load_request(&record, envelope, &keys).with_built_in_modules(&built_in_modules);
    let pack = with_fake_algorithms(|algorithms| verify_pack(&request, &AwsLcSha256, algorithms))?;
    Ok(pack)
}

/// The name and the legal text of `pack` in `language`.
fn texts_in<'a>(pack: &'a VerifiedPack, language: &str) -> (Option<&'a str>, Option<&'a str>) {
    (pack.name(language), pack.legal_text(language))
}

/// Gives each English text of `member` the same one in `pt-BR`.
fn add_portuguese(member: &mut Value) {
    match member {
        Value::Object(members) => {
            if let Some(english) = members.get("en").cloned() {
                members.insert("pt-BR".to_owned(), english);
            }
            members.values_mut().for_each(add_portuguese);
        }
        Value::Array(entries) => entries.iter_mut().for_each(add_portuguese),
        _ => {}
    }
}

/// The sample pack in `en` and `pt-BR`, with another name and legal text in the second.
fn signed_pack_in_two_languages() -> Result<String, serde_json::Error> {
    signed_sample_pack_with(|manifest| {
        manifest.values_mut().for_each(add_portuguese);
        if let Some(catalog) = manifest.get_mut("catalog") {
            catalog["languages"] = json!(["en", "pt-BR"]);
        }
        manifest.insert(
            "identity".to_owned(),
            json!({ "name": { "en": "Sample pack", "pt-BR": "Pacote de amostra" } }),
        );
        manifest.insert(
            "disclaimer".to_owned(),
            json!({ "text": { "en": "Sample disclaimer.", "pt-BR": "Aviso de amostra." } }),
        );
    })
}

#[test]
fn loaded_pack_gives_its_texts_and_modules() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert(
            "identity".to_owned(),
            json!({ "name": { "en": "Sample pack" } }),
        );
        manifest.insert(
            "disclaimer".to_owned(),
            json!({ "text": { "en": LEGAL_TEXT } }),
        );
        manifest.insert(
            "required_modules".to_owned(),
            json!(["sample-b", "sample-a", "sample-b"]),
        );
    })
    .expect("the sample manifest is a JSON object");
    let pack = loaded_with_modules(&envelope, &["sample-a", "sample-b"]).expect("the pack loads");
    let in_two_languages = signed_pack_in_two_languages().expect("the manifest is a JSON object");
    let in_two_languages =
        loaded_with_modules(&in_two_languages, &["sample-module"]).expect("the pack loads");

    assert_eq!(
        (
            pack.id().as_str(),
            // `EN` is not spelled as the catalog spells its language.
            ["en", "fr", "EN"].map(|language| texts_in(&pack, language)),
            pack.required_modules()
                .map(ModuleId::as_str)
                .collect::<Vec<_>>(),
            texts_in(&in_two_languages, "pt-BR"),
        ),
        (
            "sample-pack",
            [
                (Some("Sample pack"), Some(LEGAL_TEXT)),
                (None, None),
                (None, None)
            ],
            vec!["sample-a", "sample-b"],
            (Some("Pacote de amostra"), Some("Aviso de amostra.")),
        )
    );
}

#[test]
fn pack_with_no_required_module() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.remove("required_modules");
    })
    .expect("the sample manifest is a JSON object");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let pack = load(&record, &envelope, &keys, &AwsLcSha256).expect("the pack loads");

    assert_eq!(
        pack.required_modules().collect::<Vec<_>>(),
        Vec::<&ModuleId>::new()
    );
}
