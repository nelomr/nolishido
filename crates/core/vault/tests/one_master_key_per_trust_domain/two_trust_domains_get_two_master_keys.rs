// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Two trust domains get two master keys" (vault, Q4): with no item for the trust domains
//! `app` and `other`, a file key request in each leaves two keychain items, one per trust domain
//! under the accounts `master-key.app` and `master-key.other`, whose master keys differ. The items
//! are parsed here, independently of the vault's writer (G30 S6).

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};
use zeroize::Zeroizing;

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const APP_ACCOUNT: &str = "master-key.app";

const OTHER_ACCOUNT: &str = "master-key.other";

/// The master key decoded from the keychain item stored under `account`: `None` when there is no
/// item, or its document is not JSON with a standard base64 string `master_key`.
fn stored_master_key(keychain: &MemoryKeychain, account: &str) -> Option<Zeroizing<Vec<u8>>> {
    let secret = keychain.secret(BUNDLE_ID, account)?;
    let document: serde_json::Value = serde_json::from_slice(&secret).ok()?;
    let encoded = document["master_key"].as_str()?;
    STANDARD.decode(encoded).ok().map(Zeroizing::new)
}

#[test]
fn two_trust_domains_get_two_master_keys() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let other = TrustDomainId::new("other".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    // The scenario's THEN names only the keychain items, not the returned file keys.
    let _app_file_key = vault.file_key(&app, &settings, FilesExist::No);
    let _other_file_key = vault.file_key(&other, &settings, FilesExist::No);

    assert_eq!(
        keychain.item_names(),
        vec![
            (BUNDLE_ID.to_owned(), APP_ACCOUNT.to_owned()),
            (BUNDLE_ID.to_owned(), OTHER_ACCOUNT.to_owned()),
        ],
        "exactly two keychain items must exist, one per trust domain"
    );
    let app_master_key = stored_master_key(&keychain, APP_ACCOUNT)
        .expect("the item of the trust domain app holds a base64 master key");
    let other_master_key = stored_master_key(&keychain, OTHER_ACCOUNT)
        .expect("the item of the trust domain other holds a base64 master key");
    // Compared without `assert_ne!` so a failure never prints key bytes.
    assert!(
        *app_master_key != *other_master_key,
        "the master keys of the two trust domains must differ"
    );
}
