// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Catalog checked with the pack": a catalog that its format refuses, judged after the
//! values of the manifest, its shape, its sections and its assets, and before the rules of its members; the
//! values counted in the catalog alone; a catalog that cannot be read; and one that holds a member of a
//! later schema. Each pack is signed by the sample publisher and listed in the valid chain.

use nolishido_pack::PackError;
use nolishido_trust::TrustError;
use serde_json::{Map, Value, json};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::loaded;
use crate::sample_pack::{sample_manifest, signed_pack};
use crate::valid_chain::{ValidChain, installed};

const SAMPLE_CATALOG: &str = include_str!("../golden/sample_catalog.json");

/// The JSON escape of half a surrogate pair, which no text can hold.
const LONE_SURROGATE: &str = r"\ud800";

/// The sample manifest, changed by `edit`, whose catalog holds a lone surrogate in the place of a word.
fn manifest_with_an_unreadable_catalog(
    edit: impl FnOnce(&mut Map<String, Value>),
) -> Result<String, serde_json::Error> {
    let mut manifest = sample_manifest()?;
    edit(&mut manifest);
    Ok(Value::Object(manifest)
        .to_string()
        .replace("On loan", LONE_SURROGATE))
}

/// The code and the place in its catalog of the refusal when `envelope`, listed in the valid chain, is
/// installed; `Ok` when it is accepted. The outer error is a fixture failure.
fn installed_with_place(envelope: &str) -> Result<Result<(), (String, String)>, TrustError> {
    let chain = ValidChain::listing(envelope)?;
    Ok(chain.install(envelope).map(|_| ()).map_err(|error| {
        let place = match &error {
            PackError::Catalog(catalog) => catalog.at(),
            _ => "no place in the catalog".to_owned(),
        };
        (error.code(), place)
    }))
}

#[test]
fn pack_with_an_empty_catalog_is_refused() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), json!({}));
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");
    let load = loaded(&envelope).expect("the publishers list lists the publisher");

    let refused = Err("Catalog.Shape".to_owned());
    assert_eq!((install, load), (refused.clone(), refused));
}

#[test]
fn pack_with_an_unknown_catalog_schema_is_refused() {
    let mut catalog: Value =
        serde_json::from_str(SAMPLE_CATALOG).expect("the sample catalog is JSON");
    catalog["catalog_schema"] = json!(3);
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), catalog);
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");

    assert_eq!(install, Err("Catalog.UnknownSchema".to_owned()));
}

#[test]
fn reading_aid_in_a_schema_1_catalog_of_a_pack_is_refused() {
    let mut catalog: Value =
        serde_json::from_str(SAMPLE_CATALOG).expect("the sample catalog is JSON");
    catalog["types"][0]["inputs"][0]["marks"] = json!({ "en": ["at"] });
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), catalog);
    })
    .expect("the sample manifest is a JSON object");

    let install = installed_with_place(&envelope).expect("the valid chain lists the pack");

    assert_eq!(
        install,
        Err((
            "Catalog.Shape".to_owned(),
            "/types/0/inputs/0/marks".to_owned()
        ))
    );
}

#[test]
fn earlier_fault_keeps_its_code() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), json!({}));
        // "Sample asset." in standard base64 without its "==" padding.
        manifest.insert(
            "assets".to_owned(),
            json!({ "logo": { "media_type": "text/plain", "data": "U2FtcGxlIGFzc2V0Lg" } }),
        );
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");

    assert_eq!(install, Err("Malformed.Base64".to_owned()));
}

#[test]
fn catalog_with_too_many_values_is_refused() {
    // 100,000 values, then 100,001: the catalog, its schema, the list and what the list holds. Within the
    // limit, the fault is the list itself, a member the format does not define.
    for (zeros, code) in [(99_997, "Catalog.Shape"), (99_998, "Catalog.Limit")] {
        let catalog = json!({ "catalog_schema": 1, "filler": vec![0; zeros] });
        let envelope = signed_sample_pack_with(|manifest| {
            manifest.insert("catalog".to_owned(), catalog);
        })
        .expect("the sample manifest is a JSON object");

        let install = installed(&envelope).expect("the valid chain lists the pack");

        assert_eq!(install, Err(code.to_owned()), "a list of {zeros} zeros");
    }
}

#[test]
fn values_outside_the_catalog_are_not_counted() {
    let catalog: Value = serde_json::from_str(SAMPLE_CATALOG).expect("the sample catalog is JSON");
    // 100,001 values: the theme, the list and what the list holds.
    let theme = json!({ "filler": vec![0; 99_999] });
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), catalog);
        manifest.insert("theme".to_owned(), theme);
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");

    assert_eq!(install, Ok(()));
}

#[test]
fn catalog_that_cannot_be_read_is_refused_by_its_own_format() {
    let manifest =
        manifest_with_an_unreadable_catalog(|_| {}).expect("the sample manifest is a JSON object");
    // The manifest is one line, and the reader stops at the character after the escape.
    let column = manifest
        .find(LONE_SURROGATE)
        .map(|start| start + LONE_SURROGATE.len() + 1)
        .expect("the catalog holds the lone surrogate");

    let refusal =
        installed_with_place(&signed_pack(&manifest)).expect("the valid chain lists the pack");

    assert_eq!(
        refusal,
        Err((
            "Catalog.Shape".to_owned(),
            format!("line 1, column {column}")
        ))
    );
}

#[test]
fn unknown_schema_wins_over_a_catalog_that_cannot_be_read() {
    let manifest = manifest_with_an_unreadable_catalog(|manifest| {
        manifest["catalog"]["catalog_schema"] = json!(3);
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&signed_pack(&manifest)).expect("the valid chain lists the pack");

    assert_eq!(install, Err("Catalog.UnknownSchema".to_owned()));
}

#[test]
fn missing_section_wins_over_a_catalog_that_cannot_be_read() {
    let manifest = manifest_with_an_unreadable_catalog(|manifest| {
        manifest.remove("disclaimer");
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&signed_pack(&manifest)).expect("the valid chain lists the pack");

    assert_eq!(install, Err("MissingSection.Disclaimer".to_owned()));
}
