// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Unavailable keychain gives no key" (vault): with a keychain that fails every read and
//! write, a file key request for the trust domain `app` is refused with the keychain-unavailable
//! error and no file key is returned. The request states that no store file exists, the path that
//! would otherwise create a master key, so a fallback to an in-memory key would be caught.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, KeychainError, TrustDomainId,
    Vault, VaultError,
};

use crate::failing_keychain::FailingKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn unavailable_keychain_gives_no_key() {
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(FailingKeychain),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    let result = vault.file_key(&app, &settings, FilesExist::No);

    // Checked with `matches!` so a failure never prints a returned file key; an `Err` also proves
    // that no file key is returned.
    assert!(
        matches!(
            result,
            Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
        ),
        "the vault must refuse with the keychain-unavailable error and return no file key"
    );
}
