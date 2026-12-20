// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Recording a format version without a master key is refused" (vault, Q4, G32): with no
//! keychain item for the trust domain `app`, recording the cipher format version 4 for the file id
//! `settings` is refused with the missing-master-key error, and the keychain is never written and
//! still holds no item.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, CipherFormatVersion, FileId, KeyProvider, TrustDomainId, Vault,
    VaultError,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn recording_a_format_version_without_a_master_key_is_refused() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    let result = vault.record_cipher_format(&app, &settings, CipherFormatVersion::new(4));

    // `VaultError` has no `PartialEq`, so the result is matched; it holds no key material to print.
    assert!(
        matches!(result, Err(VaultError::MissingMasterKey)),
        "the vault must refuse with the missing-master-key error, got {result:?}"
    );
    assert_eq!(
        keychain.write_count(),
        0,
        "the refused record must make no keychain write"
    );
    assert!(
        keychain.item_names().is_empty(),
        "the keychain must still hold no item for the trust domain app"
    );
}
