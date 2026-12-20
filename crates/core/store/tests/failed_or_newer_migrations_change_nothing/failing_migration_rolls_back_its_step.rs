// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Failing migration rolls back its step" (store, Q11, G55 item 1): a `settings.db` at
//! `user_version` 1, set up by direct SQL over a file first opened with no migrations, and a module
//! whose second migration writes a `leftover` table and then fails. Opening fails with the
//! migration error naming position 2; reopening with one trivial migration (no step pending) reads
//! `user_version` 1 and no `leftover` table.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::schema_reads::{ONE_TRIVIAL, objects_named, user_version};

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The first migration is already applied; the second writes `leftover`, then fails.
const FAILING_SECOND: &[Migration] = &[
    Migration { sql: "SELECT 1;" },
    Migration {
        sql: "CREATE TABLE leftover (x); INSERT INTO missing_table VALUES (1);",
    },
];

#[test]
fn failing_migration_rolls_back_its_step() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = || ModuleName::new("settings").expect("the module name is valid");
    let mut first = Store::open(app_data.path(), settings(), &[], &vault, &app)
        .expect("the store opens the module settings with no migrations");
    first
        .connection_mut()
        .execute_batch("CREATE TABLE ok (x); PRAGMA user_version = 1;")
        .expect("the file is set up at user_version 1 by direct SQL");
    drop(first);

    let error = Store::open(app_data.path(), settings(), FAILING_SECOND, &vault, &app).err();

    assert!(
        matches!(error, Some(StoreError::Migration { position: 2 })),
        "opening must fail with Migration {{ position: 2 }}, got {error:?}"
    );
    let reopened = Store::open(app_data.path(), settings(), ONE_TRIVIAL, &vault, &app)
        .expect("the store reopens the module settings with no step pending");
    assert_eq!(user_version(&reopened), Ok(1), "user_version must stay 1");
    assert_eq!(
        objects_named(&reopened, "leftover"),
        Ok(0),
        "nothing the second migration wrote may remain"
    );
}
