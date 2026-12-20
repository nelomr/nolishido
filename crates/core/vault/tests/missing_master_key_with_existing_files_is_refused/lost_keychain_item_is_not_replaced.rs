// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Lost keychain item is not replaced" (vault, Q5): with no keychain item for the trust
//! domain `app` and a caller stating that a store file of that trust domain exists, a file key
//! request is refused with the missing-master-key error and the keychain still holds no item.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault, VaultError,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn lost_keychain_item_is_not_replaced() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    let result = vault.file_key(&app, &settings, FilesExist::Yes);

    // Checked with `matches!` so a failure never prints a returned file key.
    assert!(
        matches!(result, Err(VaultError::MissingMasterKey)),
        "the vault must refuse with the missing-master-key error"
    );
    assert!(
        keychain.item_names().is_empty(),
        "the keychain must still hold no item for the trust domain app"
    );
}
