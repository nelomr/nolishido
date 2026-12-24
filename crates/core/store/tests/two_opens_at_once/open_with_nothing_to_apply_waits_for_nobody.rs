// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Open with nothing to apply waits for nobody" (store): a `settings.db` at `user_version` 1 and
//! a connection to it in a transaction that holds the write lock. Opening the module, which has one
//! migration, succeeds.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store};
use nolishido_vault::{BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const MIGRATIONS: &[Migration] = &[Migration {
    sql: "CREATE TABLE ran (position INTEGER NOT NULL);",
}];

#[test]
fn open_with_nothing_to_apply_waits_for_nobody() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = || ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
    );
    let writer = Store::open(app_data.path(), settings(), MIGRATIONS, &vault, &app)
        .expect("the store opens the module and applies its migration");
    writer
        .connection()
        .execute_batch("BEGIN IMMEDIATE")
        .expect("the first connection takes the write lock");

    let error = Store::open(app_data.path(), settings(), MIGRATIONS, &vault, &app).err();

    assert!(
        error.is_none(),
        "opening with nothing to apply must succeed while another connection writes, got {error:?}"
    );
}
