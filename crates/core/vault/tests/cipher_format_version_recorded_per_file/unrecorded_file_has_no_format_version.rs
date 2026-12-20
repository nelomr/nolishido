// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Unrecorded file has no format version" (vault, Q4): in the trust domain `app`, whose
//! master key is created by a first file key request and which holds a record only for the file id
//! `settings` (version 4), reading the cipher format version of the file id `monitors` returns none.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, FilesExist, KeyProvider,
    TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn unrecorded_file_has_no_format_version() {
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    let monitors = FileId::new("monitors".to_owned()).expect("the file id is valid");
    vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the first file key request creates the trust domain's master key");
    vault
        .record_cipher_format(&app, &settings, CipherFormatVersion::new(4))
        .expect("the vault records the cipher format version of settings");

    let result = vault.cipher_format(&app, &monitors);

    // `VaultError` has no `PartialEq`, so the result is matched; it holds no key material to print.
    assert!(
        matches!(result, Ok(None)),
        "the vault must return no cipher format version for monitors, which has no record, got \
         {result:?}"
    );
}
