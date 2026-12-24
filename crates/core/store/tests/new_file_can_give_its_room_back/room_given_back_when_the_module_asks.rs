// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Room given back when the module asks" (store): a new `settings.db`, closed and opened
//! again, takes rows of 1 MB in all, which are then deleted. Its number of pages is still that of
//! before the deletion, and after `PRAGMA incremental_vacuum` has run to its end it is under a
//! tenth of it.

use std::sync::Arc;

use nolishido_store::rusqlite::{self, Connection};
use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// 1,024 rows of 1,024 bytes each.
const ROWS_OF_ONE_MEGABYTE: &str = "
    CREATE TABLE entries (value BLOB NOT NULL);
    WITH RECURSIVE counter(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM counter WHERE n < 1024)
    INSERT INTO entries (value) SELECT zeroblob(1024) FROM counter;";

fn page_count(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row("PRAGMA page_count", [], |row| row.get(0))
}

/// `PRAGMA incremental_vacuum` stepped until it has no more rows: each step frees one page.
fn give_room_back(connection: &Connection) -> rusqlite::Result<()> {
    let mut statement = connection.prepare("PRAGMA incremental_vacuum")?;
    let mut rows = statement.query([])?;
    while rows.next()?.is_some() {}
    Ok(())
}

#[test]
fn room_given_back_when_the_module_asks() {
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
    let connection = second.connection();
    connection
        .execute_batch(ROWS_OF_ONE_MEGABYTE)
        .expect("the rows are written");
    let before_deletion = page_count(connection).expect("the number of pages reads");
    connection
        .execute("DELETE FROM entries", [])
        .expect("the rows are deleted");

    let kept = page_count(connection).expect("the number of pages reads");
    give_room_back(connection).expect("the incremental vacuum runs to its end");
    let left = page_count(connection).expect("the number of pages reads");

    assert_eq!(
        kept, before_deletion,
        "the deletion alone must give no page back"
    );
    assert!(
        left * 10 < kept,
        "the pages left must be under a tenth of {kept}, got {left}"
    );
}
