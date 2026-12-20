// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "An unlistable trust domain directory is refused" (store, G53, Q5): with `<dir>/app`
//! present but not a listable directory (a regular file, a portable stand-in for any listing error
//! other than not-found), opening the module `settings` in the trust domain `app` is refused with
//! the store's I/O error and the keychain holds no item for `app`: a listing error never reads as
//! "no files exist", so no new master key is created while files may exist.

use std::fs;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const APP_ACCOUNT: &str = "master-key.app";

#[test]
fn an_unlistable_trust_domain_directory_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    fs::write(app_data.path().join("app"), b"not a directory")
        .expect("a regular file named app is written");
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");

    let opened = Store::open(app_data.path(), settings, &[], &vault, &app);

    assert!(
        matches!(opened, Err(StoreError::Io(_))),
        "the store must refuse with its I/O error, got {opened:?}"
    );
    assert!(
        !keychain
            .item_names()
            .contains(&(BUNDLE_ID.to_owned(), APP_ACCOUNT.to_owned())),
        "the keychain must hold no item for the trust domain app"
    );
}
