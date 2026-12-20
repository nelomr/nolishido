// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "New file records its cipher format version" (store, B7): after the store creates
//! `app/settings.db` over an empty app data directory, the vault holds cipher format version 4 (the
//! pinned `SQLCipher` 4.x engine's) for the file id `settings` of the trust domain `app`.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, KeyProvider, TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn new_file_records_its_cipher_format_version() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );

    let created = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store creates app/settings.db");
    drop(created);

    let settings_file = FileId::new("settings".to_owned()).expect("the file id is valid");
    let recorded = vault.cipher_format(&app, &settings_file);
    assert!(
        matches!(recorded, Ok(Some(version)) if version == CipherFormatVersion::new(4)),
        "the vault must hold cipher format version 4 for the file id settings, got {recorded:?}"
    );
}
