// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File made before" (store): the committed `SQLCipher` 4.x fixture, made with
//! `auto_vacuum` off, is copied to `<dir>/app/settings.db` and opened by the store with its test
//! master key and the one migration it already has: its rows read back and `PRAGMA auto_vacuum`
//! is 0.

use std::path::Path;
use std::sync::Arc;

use nolishido_store::rusqlite::{self, Connection};
use nolishido_store::{Migration, ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::master_key_item::master_key_item;
use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// The fixture's test master key, as `sqlcipher-4.json` records it.
const FIXTURE_MASTER_KEY: [u8; 32] = [0x11; 32];

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sqlcipher-4.db");

/// Already applied to the fixture, which is at `user_version` 1.
const MIGRATIONS: &[Migration] = &[Migration {
    sql: "CREATE TABLE entries(value TEXT NOT NULL);",
}];

fn rows_of(connection: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut statement = connection.prepare("SELECT value FROM entries ORDER BY rowid")?;
    statement.query_map([], |row| row.get(0))?.collect()
}

#[test]
fn file_made_before() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let domain_dir = app_data.path().join("app");
    std::fs::create_dir(&domain_dir).expect("the trust domain directory is created");
    std::fs::copy(Path::new(FIXTURE), domain_dir.join("settings.db"))
        .expect("the fixture is copied to its module file");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::with_item(
            BUNDLE_ID,
            ACCOUNT,
            master_key_item(&FIXTURE_MASTER_KEY),
        )),
        Arc::new(AwsLcRandomBytes),
    );

    let opened = Store::open(app_data.path(), settings, MIGRATIONS, &vault, &app)
        .expect("the store opens the 4.x fixture");

    let rows = rows_of(opened.connection()).expect("the rows read");
    let auto_vacuum = opened
        .connection()
        .query_row("PRAGMA auto_vacuum", [], |row| row.get::<_, i64>(0))
        .expect("the auto_vacuum setting reads");
    assert_eq!(rows, ["alpha", "beta", "gamma"], "the rows must read back");
    assert_eq!(auto_vacuum, 0, "PRAGMA auto_vacuum must stay 0");
}
