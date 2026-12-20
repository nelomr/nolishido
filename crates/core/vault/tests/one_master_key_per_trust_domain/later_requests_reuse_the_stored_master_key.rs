// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Later requests reuse the stored master key" (vault, Q4): once an earlier request has
//! created the keychain item of the trust domain `app`, a second request for the file key of the
//! same file makes no keychain write (so no item is created or rewritten) and returns the same file
//! key as the earlier request.

use std::sync::Arc;

use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn later_requests_reuse_the_stored_master_key() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    let earlier = vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the earlier request creates the item and returns a file key");
    let writes_before = keychain.write_count();

    let later = vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the later request returns a file key");

    assert_eq!(
        keychain.write_count(),
        writes_before,
        "the later request must not create or rewrite any keychain item"
    );
    // Compared without `assert_eq!` so a failure never prints key bytes.
    assert!(
        *later.expose_hex() == *earlier.expose_hex(),
        "the later file key must equal the earlier one"
    );
}
