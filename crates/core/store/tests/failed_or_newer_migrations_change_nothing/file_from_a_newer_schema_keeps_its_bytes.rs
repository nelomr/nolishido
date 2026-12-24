// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File from a newer schema keeps its bytes" (store): a closed `settings.db`, made by
//! the store and set at `user_version` 4 by direct SQL, opened with three migrations is refused
//! with the newer-schema error, and `app/settings.db` is byte-for-byte unchanged.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// Three migrations, one fewer than the file's `user_version`.
const THREE: &[Migration] = &[
    Migration { sql: "SELECT 1;" },
    Migration { sql: "SELECT 1;" },
    Migration { sql: "SELECT 1;" },
];

#[test]
fn file_from_a_newer_schema_keeps_its_bytes() {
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
    let file = app_data.path().join("app").join("settings.db");
    let before = std::fs::read(&file).expect("the closed file reads");

    let error = Store::open(app_data.path(), settings(), THREE, &vault, &app).err();

    assert!(
        matches!(error, Some(StoreError::NewerSchema)),
        "opening must be refused with NewerSchema, got {error:?}"
    );
    let after = std::fs::read(&file).expect("the refused file reads");
    assert!(
        after == before,
        "app/settings.db must be byte-for-byte unchanged"
    );
}
