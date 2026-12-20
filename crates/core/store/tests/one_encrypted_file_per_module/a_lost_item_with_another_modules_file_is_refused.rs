// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "A lost item with another module's file is refused" (store, G45, G49 item 1): with
//! `app/settings.db` created through the store and the keychain item of the trust domain `app` then
//! lost (a second vault, same bundle id, over a keychain with no item), opening the new module
//! `monitors` in `app` is refused with the vault's missing-master-key error and `app/` still holds
//! exactly `settings.db`: any `*.db` of the trust domain counts as an existing file, not only
//! `monitors.db`.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault, VaultError};

use crate::directory_entries::entry_names;
use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn a_lost_item_with_another_modules_file_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let creating_vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let settings_connection = Store::open(app_data.path(), settings, &[], &creating_vault, &app)
        .expect("the store opens the module settings in the trust domain app");
    drop(settings_connection);
    let vault_without_item = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let monitors = ModuleName::new("monitors").expect("the module name is valid");

    let opened = Store::open(app_data.path(), monitors, &[], &vault_without_item, &app);

    assert!(
        matches!(opened, Err(StoreError::Vault(VaultError::MissingMasterKey))),
        "the store must refuse with the vault's missing-master-key error, got {opened:?}"
    );
    drop(opened);
    assert_eq!(
        entry_names(&app_data.path().join("app")).ok(),
        Some(BTreeSet::from(["settings.db".to_owned()])),
        "no file may be created: app/ must still hold exactly settings.db"
    );
}
