// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Every module file asks for a full flush" (store): with the module `settings` of the
//! trust domain `app` opened once and closed, the connection the store returns when it opens it
//! again reads `PRAGMA fullfsync` as 1.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn every_module_file_asks_for_a_full_flush() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let first = Store::open(app_data.path(), settings.clone(), &[], &vault, &app)
        .expect("the store opens the module settings");
    drop(first);

    let second = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings again");

    let fullfsync = second
        .connection()
        .query_row("PRAGMA fullfsync", [], |row| row.get::<_, i64>(0))
        .expect("the fullfsync setting reads");
    assert_eq!(fullfsync, 1, "PRAGMA fullfsync must be 1");
}
