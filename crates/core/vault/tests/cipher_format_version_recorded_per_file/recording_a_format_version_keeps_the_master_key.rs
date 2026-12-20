// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Recording a format version keeps the master key" (vault, Q4): in the trust domain `app`,
//! whose master key is created by a first file key request for the file id `settings`, recording the
//! cipher format version 4 for `settings` leaves the master key as it was, observed through the file
//! keys (G43 item 4): the file key of `settings` derived afterwards equals the one derived before the
//! record. The keys are compared through the public `FileKey::expose_hex` (G38), never with
//! `assert_eq!`, so a failure prints no key.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, FilesExist, KeyProvider,
    TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn recording_a_format_version_keeps_the_master_key() {
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    let before = vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the first file key request creates the trust domain's master key");

    vault
        .record_cipher_format(&app, &settings, CipherFormatVersion::new(4))
        .expect("the vault records the cipher format version of settings");

    let after = vault
        .file_key(&app, &settings, FilesExist::Yes)
        .expect("the file key request after the record reads the trust domain's master key");
    // Compared without `assert_eq!` so a failure never prints key bytes.
    assert!(
        *before.expose_hex() == *after.expose_hex(),
        "the file key of settings derived after the record must equal the one derived before it"
    );
}
