// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Catalog checked with the pack": a catalog that its format refuses, after every other
//! check of the pack, and the values counted in the catalog alone; each pack signed by the sample
//! publisher and listed in the valid chain.

use nolishido_pack::verify_pack;
use nolishido_trust::{PublisherId, RoleKeys, TrustError};
use serde_json::{Value, json};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::publishers_list_payload::{acquired_list, publishers_list_text};
use crate::sample_pack::SAMPLE_PUBLISHER_ID;
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;
use crate::valid_chain::ValidChain;

const SAMPLE_CATALOG: &str = include_str!("../golden/sample_catalog.json");

/// The code of the refusal when `envelope`, listed in the valid chain, is installed; `Ok` when it is
/// accepted. The outer error is a fixture failure.
fn installed(envelope: &str) -> Result<Result<(), String>, TrustError> {
    let chain = ValidChain::listing(envelope)?;
    Ok(chain
        .install(envelope)
        .map(|_| ())
        .map_err(|error| error.code()))
}

/// The sample publisher's keys as the valid chain's publishers list lists them.
fn listed_publisher_keys() -> Result<RoleKeys, TrustError> {
    let roles = NolishidoRoles::seeded();
    let trust_roots = roles.trust_roots()?;
    let list = acquired_list(
        &roles.publishers,
        trust_roots.primary().root(),
        &publishers_list_text(),
    )?;
    let publisher = list.require_publisher(&PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned()))?;
    Ok(publisher.keys().clone())
}

/// The code of the refusal when `envelope` is loaded as an installed pack; `Ok` when it is accepted. The
/// outer error is a fixture failure.
fn loaded(envelope: &str) -> Result<Result<(), String>, TrustError> {
    let keys = listed_publisher_keys()?;
    let result =
        with_fake_algorithms(|algorithms| verify_pack(envelope.as_bytes(), &keys, algorithms));
    Ok(result.map(|_| ()).map_err(|error| error.code()))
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
    catalog["catalog_schema"] = json!(2);
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), catalog);
    })
    .expect("the sample manifest is a JSON object");

    let install = installed(&envelope).expect("the valid chain lists the pack");

    assert_eq!(install, Err("Catalog.UnknownSchema".to_owned()));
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
