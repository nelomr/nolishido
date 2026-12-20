// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Applied migrations are not run again" (store, Q11, G55 item 1): a `settings.db` at
//! `user_version` 2 whose `ran` table holds 1 and 2, set up by direct SQL over a file first opened
//! with no migrations, reopened with three migrations: only the third runs and `user_version` is 3.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::ran_migrations::{MIGRATIONS, ran_positions, user_version};

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn applied_migrations_are_not_run_again() {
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
        .execute_batch(
            "CREATE TABLE ran (position INTEGER NOT NULL);
             INSERT INTO ran VALUES (1);
             INSERT INTO ran VALUES (2);
             PRAGMA user_version = 2;",
        )
        .expect("the file is set up at user_version 2 by direct SQL");
    drop(first);

    let reopened = Store::open(app_data.path(), settings(), MIGRATIONS, &vault, &app)
        .expect("the store reopens the module settings with three migrations");

    assert_eq!(user_version(&reopened), Ok(3), "user_version must be 3");
    assert_eq!(
        ran_positions(&reopened),
        Ok(vec![1, 2, 3]),
        "only the third migration must have run on top of rows 1 and 2"
    );
}
