// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Recorded format version is read back" (vault, Q4): in the trust domain `app`, whose
//! master key is created by a first file key request and which holds no record for the file id
//! `settings`, the cipher format version 4 recorded for `settings` is the version read back for it.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, FilesExist, KeyProvider,
    TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn recorded_format_version_is_read_back() {
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the first file key request creates the trust domain's master key");

    vault
        .record_cipher_format(&app, &settings, CipherFormatVersion::new(4))
        .expect("the vault records the cipher format version of settings");

    let read_back = vault.cipher_format(&app, &settings);
    // `VaultError` has no `PartialEq`, so the result is matched; it holds no key material to print.
    assert!(
        matches!(read_back, Ok(Some(version)) if version == CipherFormatVersion::new(4)),
        "the vault must return the recorded cipher format version 4 for settings, got {read_back:?}"
    );
}
