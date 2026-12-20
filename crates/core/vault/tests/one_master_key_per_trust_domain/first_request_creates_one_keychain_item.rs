// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "First request creates one keychain item" (vault, Q4, Q5): a first file key request in
//! the trust domain `app`, with no item and no store file, leaves exactly one keychain item, under
//! the bundle id and the account `master-key.app`, whose document `{"v":1,"master_key":...,
//! "files":...}` holds a 32-byte master key. The item is parsed here, independently of the vault's
//! writer (G30 S6).

use std::collections::BTreeSet;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

#[test]
fn first_request_creates_one_keychain_item() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    // The scenario's THEN names only the keychain item, not the returned file key.
    let _file_key = vault.file_key(&app, &settings, FilesExist::No);

    assert_eq!(
        keychain.item_names(),
        vec![(BUNDLE_ID.to_owned(), ACCOUNT.to_owned())],
        "exactly one keychain item must exist, for the trust domain app"
    );
    let secret = keychain
        .secret(BUNDLE_ID, ACCOUNT)
        .expect("the item of the trust domain app exists");
    let document: serde_json::Value =
        serde_json::from_slice(&secret).expect("the item holds a JSON document");
    let members: BTreeSet<&str> = document
        .as_object()
        .expect("the item document is a JSON object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(members, BTreeSet::from(["files", "master_key", "v"]));
    assert_eq!(document["v"], 1, "the item document is version 1");
    let master_key = STANDARD
        .decode(
            document["master_key"]
                .as_str()
                .expect("the master key is a base64 string"),
        )
        .expect("the master key is standard base64");
    assert_eq!(master_key.len(), 32, "the master key is 32 bytes");
}
