// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Missing master key leaves the file untouched" (store, Q5): with `app/settings.db`
//! created through the store and the keychain item of the trust domain `app` then lost (a second
//! vault, same bundle id, over a keychain with no item), opening the module `settings` in `app` is
//! refused with the vault's missing-master-key error and `app/settings.db` is byte-for-byte
//! unchanged.

use std::fs;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault, VaultError};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn missing_master_key_leaves_the_file_untouched() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let settings_file = app_data.path().join("app").join("settings.db");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let creating_vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let created = Store::open(
        app_data.path(),
        settings.clone(),
        &[],
        &creating_vault,
        &app,
    )
    .expect("the store opens the module settings in the trust domain app");
    drop(created);
    let vault_without_item = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    // Read now, unwrapped after the open, so the scenario's refusal is the first thing checked.
    let bytes_before = fs::read(&settings_file);

    let opened = Store::open(app_data.path(), settings, &[], &vault_without_item, &app);

    assert!(
        matches!(opened, Err(StoreError::Vault(VaultError::MissingMasterKey))),
        "the store must refuse with the vault's missing-master-key error, got {opened:?}"
    );
    drop(opened);
    let bytes_before = bytes_before.expect("app/settings.db existed before the refused open");
    // Compared without `assert_eq!` so a failure does not print the whole file.
    assert!(
        fs::read(&settings_file).ok().as_deref() == Some(bytes_before.as_slice()),
        "app/settings.db must be byte-for-byte unchanged"
    );
}
