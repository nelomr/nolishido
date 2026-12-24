// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File that gets a newer schema during the open is refused" (store): a new `settings.db` and a
//! module with two migrations. While its open is between the first and the second, a program that knows
//! three migrations brings the file to `user_version` 3. The open is refused with the newer-schema error,
//! and `user_version` is still 3.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::other_open;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The three migrations of the newer program; the module that is refused has the first two.
const MIGRATIONS: &[Migration] = &[
    Migration {
        sql: "CREATE TABLE ran (position INTEGER NOT NULL); INSERT INTO ran VALUES (1);",
    },
    Migration {
        sql: "INSERT INTO ran VALUES (2);",
    },
    Migration {
        sql: "INSERT INTO ran VALUES (3);",
    },
];

/// The step of the newer program: the second and third migrations, and the last position.
const NEWER_STEP: &str = "INSERT INTO ran VALUES (2), (3); PRAGMA user_version = 3;";

#[test]
fn file_that_gets_a_newer_schema_during_the_open_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = || ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
    );
    let newer = Store::open(app_data.path(), settings(), &[], &vault, &app)
        .expect("the newer program has not run its migrations yet");
    other_open::runs_after_the_first_migration(newer, NEWER_STEP);

    let error = Store::open(app_data.path(), settings(), &MIGRATIONS[..2], &vault, &app).err();

    assert!(
        matches!(error, Some(StoreError::NewerSchema)),
        "opening must fail with NewerSchema, got {error:?}"
    );
    assert!(
        other_open::is_committed(),
        "the newer program must have run its step in between"
    );
    let reopened = Store::open(app_data.path(), settings(), MIGRATIONS, &vault, &app)
        .expect("the store opens the module with the three migrations");
    let ran: Result<(String, i64), _> = reopened.connection().query_row(
        "SELECT group_concat(position), (SELECT user_version FROM pragma_user_version) FROM ran",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    assert_eq!(
        ran,
        Ok(("1,2,3".to_owned(), 3)),
        "user_version must stay 3, so that no migration is pending"
    );
}
