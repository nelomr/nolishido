// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Two opens at once run each migration once" (store): a new `settings.db` and a module with two
//! migrations. While one open is between the first and the second, another open of the same file runs the
//! second. The first open succeeds, each migration ran once, and `user_version` is 2.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store};
use nolishido_vault::{BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::other_open;

const BUNDLE_ID: &str = "com.nolishido.shell";

const MIGRATIONS: &[Migration] = &[
    Migration {
        sql: "CREATE TABLE ran (position INTEGER NOT NULL); INSERT INTO ran VALUES (1);",
    },
    Migration {
        sql: "INSERT INTO ran VALUES (2);",
    },
];

/// The step of the other open: the second migration, and its position.
const SECOND_STEP: &str = "INSERT INTO ran VALUES (2); PRAGMA user_version = 2;";

#[test]
fn two_opens_at_once_run_each_migration_once() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = || ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
    );
    let other = Store::open(app_data.path(), settings(), &[], &vault, &app)
        .expect("the other open has not run its migrations yet");
    other_open::runs_after_the_first_migration(other, SECOND_STEP);

    let opened = Store::open(app_data.path(), settings(), MIGRATIONS, &vault, &app)
        .expect("the open goes on after the other one");
    assert!(
        other_open::is_committed(),
        "the other open must have run its step in between"
    );

    let ran: Result<(String, i64), _> = opened.connection().query_row(
        "SELECT group_concat(position), (SELECT user_version FROM pragma_user_version) FROM ran",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    assert_eq!(
        ran,
        Ok(("1,2".to_owned(), 2)),
        "each migration must have run once, and user_version must be 2"
    );
}
