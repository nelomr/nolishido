// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Unknown recorded format version is refused" (store, B5, B14): with `app/settings.db`
//! created through the store and closed, and cipher format version 9 then recorded for the file id
//! `settings` through the real vault's `record_cipher_format`, opening the module `settings` in the
//! trust domain `app` is refused with the unsupported-cipher-format error and `app/settings.db` is
//! byte-for-byte unchanged.

use std::fs;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, KeyProvider, TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn unknown_recorded_format_version_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let settings_path = app_data.path().join("app").join("settings.db");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let created = Store::open(app_data.path(), settings.clone(), &[], &vault, &app)
        .expect("the store creates app/settings.db");
    drop(created);
    let settings_file = FileId::new("settings".to_owned()).expect("the file id is valid");
    vault
        .record_cipher_format(&app, &settings_file, CipherFormatVersion::new(9))
        .expect("the vault records cipher format version 9 for the file id settings");
    // Read now, unwrapped after the open, so the scenario's refusal is the first thing checked.
    let bytes_before = fs::read(&settings_path);

    let opened = Store::open(app_data.path(), settings, &[], &vault, &app);

    assert!(
        matches!(opened, Err(StoreError::UnsupportedCipherFormat)),
        "the store must refuse with the unsupported-cipher-format error, got {opened:?}"
    );
    drop(opened);
    let bytes_before = bytes_before.expect("app/settings.db existed before the refused open");
    // Compared without `assert_eq!` so a failure does not print the whole file.
    assert!(
        fs::read(&settings_path).ok().as_deref() == Some(bytes_before.as_slice()),
        "app/settings.db must be byte-for-byte unchanged"
    );
}
