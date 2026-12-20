// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "A second trust domain's first open creates its master key" (store, G45): with
//! `app/settings.db` created through a vault whose keychain has no item for the trust domain
//! `other`, opening the module `settings` in `other` with that vault succeeds, leaves a keychain item
//! for `other` (account `master-key.other`, vault spec Q4) and the file `other/settings.db` beside
//! `app/settings.db`: the `app` domain's file does not count as a file of `other`.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const OTHER_ACCOUNT: &str = "master-key.other";

#[test]
fn a_second_trust_domains_first_open_creates_its_master_key() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let other = TrustDomainId::new("other".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let app_connection = Store::open(app_data.path(), settings.clone(), &[], &vault, &app)
        .expect("the store opens the module settings in the trust domain app");
    drop(app_connection);

    let opened = Store::open(app_data.path(), settings, &[], &vault, &other);

    assert!(
        opened.is_ok(),
        "the first open in the trust domain other must succeed, got {:?}",
        opened.as_ref().err()
    );
    drop(opened);
    assert!(
        keychain
            .item_names()
            .contains(&(BUNDLE_ID.to_owned(), OTHER_ACCOUNT.to_owned())),
        "the keychain must hold an item for the trust domain other"
    );
    assert!(
        app_data.path().join("app").join("settings.db").is_file(),
        "the app data directory must hold app/settings.db"
    );
    assert!(
        app_data.path().join("other").join("settings.db").is_file(),
        "the app data directory must hold other/settings.db"
    );
}
