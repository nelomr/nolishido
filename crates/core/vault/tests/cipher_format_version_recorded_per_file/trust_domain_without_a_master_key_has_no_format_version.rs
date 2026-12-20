// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Trust domain without a master key has no format version" (vault, Q4, G32): with no
//! keychain item for the trust domain `app`, reading the cipher format version of the file id
//! `settings` of that trust domain returns none.

use std::sync::Arc;

use nolishido_vault::{AwsLcRandomBytes, BundleId, FileId, KeyProvider, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn trust_domain_without_a_master_key_has_no_format_version() {
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    let result = vault.cipher_format(&app, &settings);

    // `VaultError` has no `PartialEq`, so the result is matched; it holds no key material to print.
    assert!(
        matches!(result, Ok(None)),
        "the vault must return no cipher format version for settings of a trust domain with no \
         master key, got {result:?}"
    );
}
