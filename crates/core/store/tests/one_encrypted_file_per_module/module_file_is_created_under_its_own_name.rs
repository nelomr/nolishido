// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Module file is created under its own name" (store, G45): opening the module `settings`
//! in the trust domain `app` over an empty app data directory leaves, once the connection is
//! dropped, only the subdirectory `app` holding exactly `settings.db` (`-wal`/`-shm` exist only
//! while open).

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::directory_entries::entry_names;
use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn module_file_is_created_under_its_own_name() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");

    let connection = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");
    drop(connection);

    assert_eq!(
        entry_names(app_data.path()).ok(),
        Some(BTreeSet::from(["app".to_owned()])),
        "the app data directory must hold only the subdirectory app"
    );
    assert_eq!(
        entry_names(&app_data.path().join("app")).ok(),
        Some(BTreeSet::from(["settings.db".to_owned()])),
        "the subdirectory app must hold exactly settings.db"
    );
}
