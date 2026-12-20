// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Every module file uses WAL with synchronous FULL" (store, Q11, G48): with an empty app
//! data directory and a vault able to derive file keys, the connection the store returns for the
//! module `settings` in the trust domain `app` reads `PRAGMA journal_mode` as `wal` and
//! `PRAGMA synchronous` as 2 (`FULL`).

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The value `PRAGMA synchronous` reads for `FULL`.
const SYNCHRONOUS_FULL: i64 = 2;

#[test]
fn every_module_file_uses_wal_with_synchronous_full() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );

    let opened = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");

    let journal_mode = opened
        .connection()
        .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
        .expect("the journal mode reads");
    let synchronous = opened
        .connection()
        .query_row("PRAGMA synchronous", [], |row| row.get::<_, i64>(0))
        .expect("the synchronous setting reads");
    assert_eq!(journal_mode, "wal", "PRAGMA journal_mode must be wal");
    assert_eq!(
        synchronous, SYNCHRONOUS_FULL,
        "PRAGMA synchronous must be 2 (FULL)"
    );
}
