// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File from a newer schema is refused" (store, Q11, G55 item 1): a `settings.db` at
//! `user_version` 4, set up by direct SQL over a file first opened with no migrations, opened with
//! three migrations is refused with the newer-schema error; reopening with four trivial migrations
//! (no step pending) reads `user_version` 4.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::schema_reads::{FOUR_TRIVIAL, user_version};

const BUNDLE_ID: &str = "com.nolishido.shell";

/// Three migrations, one fewer than the file's `user_version`.
const THREE: &[Migration] = &[
    Migration { sql: "SELECT 1;" },
    Migration { sql: "SELECT 1;" },
    Migration { sql: "SELECT 1;" },
];

#[test]
fn file_from_a_newer_schema_is_refused() {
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
        .execute_batch("PRAGMA user_version = 4;")
        .expect("the file is set up at user_version 4 by direct SQL");
    drop(first);

    let error = Store::open(app_data.path(), settings(), THREE, &vault, &app).err();

    assert!(
        matches!(error, Some(StoreError::NewerSchema)),
        "opening must be refused with NewerSchema, got {error:?}"
    );
    let reopened = Store::open(app_data.path(), settings(), FOUR_TRIVIAL, &vault, &app)
        .expect("the store reopens the module settings with no step pending");
    assert_eq!(user_version(&reopened), Ok(4), "user_version must stay 4");
}
