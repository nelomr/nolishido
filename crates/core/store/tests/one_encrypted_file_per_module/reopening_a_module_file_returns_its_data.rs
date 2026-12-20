// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Reopening a module file returns its data" (store): a row written to the module
//! `settings` of the trust domain `app`, with the connection then dropped, reads back unchanged
//! after the store opens the same module again with the same vault.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ROW_VALUE: &str = "reopened row value";

#[test]
fn reopening_a_module_file_returns_its_data() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");

    let first = Store::open(app_data.path(), settings.clone(), &[], &vault, &app)
        .expect("the store opens the module settings");
    first
        .connection()
        .execute_batch("CREATE TABLE entries (value TEXT NOT NULL);")
        .expect("the table is created");
    first
        .connection()
        .execute("INSERT INTO entries (value) VALUES (?1)", [ROW_VALUE])
        .expect("the row is written");
    drop(first);

    let second = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings again");
    let read = second
        .connection()
        .query_row("SELECT value FROM entries", [], |row| {
            row.get::<_, String>(0)
        });

    assert!(
        matches!(&read, Ok(value) if value == ROW_VALUE),
        "the row must read back unchanged, got {read:?}"
    );
}
