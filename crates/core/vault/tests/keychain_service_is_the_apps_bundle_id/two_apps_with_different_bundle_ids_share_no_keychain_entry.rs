// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Two apps with different bundle ids share no keychain entry" (vault, Q4, Q9a): with one
//! keychain shared by a vault for `com.nolishido.shell` and a vault for `com.example.second-app`
//! (G30 S9), and a master key created for the trust domain `app` by the first vault, a file key
//! request of the same file in `app` to the second vault creates its own item under its own bundle
//! id, returns a different file key and leaves the first vault's item unchanged.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const FIRST_BUNDLE_ID: &str = "com.nolishido.shell";

const SECOND_BUNDLE_ID: &str = "com.example.second-app";

const ACCOUNT: &str = "master-key.app";

/// A vault for `bundle_id` over the shared `keychain`.
fn vault_for(bundle_id: BundleId, keychain: &Arc<MemoryKeychain>) -> Vault {
    Vault::new(bundle_id, keychain.clone(), Arc::new(AwsLcRandomBytes))
}

#[test]
fn two_apps_with_different_bundle_ids_share_no_keychain_entry() {
    let keychain = Arc::new(MemoryKeychain::default());
    let first_bundle_id =
        BundleId::new(FIRST_BUNDLE_ID.to_owned()).expect("the first bundle id is valid");
    let second_bundle_id =
        BundleId::new(SECOND_BUNDLE_ID.to_owned()).expect("the second bundle id is valid");
    let first_vault = vault_for(first_bundle_id, &keychain);
    let second_vault = vault_for(second_bundle_id, &keychain);
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    let first_file_key = first_vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the first vault creates its master key and returns a file key");
    let first_item_before = keychain
        .secret(FIRST_BUNDLE_ID, ACCOUNT)
        .expect("the first vault's item exists");

    let second_file_key = second_vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the second vault creates its own master key and returns a file key");

    assert_eq!(
        keychain.item_names(),
        vec![
            (SECOND_BUNDLE_ID.to_owned(), ACCOUNT.to_owned()),
            (FIRST_BUNDLE_ID.to_owned(), ACCOUNT.to_owned()),
        ],
        "each vault must keep its own item, under its own bundle id"
    );
    // Compared without `assert_ne!` so a failure never prints key bytes.
    assert!(
        *first_file_key.expose_hex() != *second_file_key.expose_hex(),
        "the two vaults' file keys must differ"
    );
    let first_item_after = keychain
        .secret(FIRST_BUNDLE_ID, ACCOUNT)
        .expect("the first vault's item still exists");
    // Compared without `assert_eq!` so a failure never prints secret bytes.
    assert!(
        *first_item_after == *first_item_before,
        "the first vault's item must be unchanged"
    );
}
