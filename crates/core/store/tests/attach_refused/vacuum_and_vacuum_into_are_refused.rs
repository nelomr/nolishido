// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "VACUUM and VACUUM INTO are refused" (store): with the module `settings` opened in the trust
//! domain `app`, the returned connection running `VACUUM`, and `VACUUM INTO` a new file in the app data
//! directory, fails each time, and no file is created.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn vacuum_and_vacuum_into_are_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let copy = app_data.path().join("copy.db");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
    );
    let opened = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");

    let vacuum = opened.connection().execute("VACUUM", []);
    let vacuum_into = opened.connection().execute(
        "VACUUM INTO ?1",
        [copy.to_str().expect("the temporary path is valid UTF-8")],
    );

    assert!(vacuum.is_err(), "VACUUM must fail, got {vacuum:?}");
    assert!(
        vacuum_into.is_err(),
        "VACUUM INTO a new file must fail, got {vacuum_into:?}"
    );
    assert!(
        !copy.exists(),
        "no file may be created by the refused VACUUM INTO"
    );
}
