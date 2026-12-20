// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Wrong key cannot read the file" (store, Q5): with `app/settings.db` written through the
//! store with its file key, holding one row, and closed, opening the module `settings` in `app`
//! through a second vault, same bundle id, whose keychain item for `app` holds another master key
//! (so another 32-byte file key) fails with the wrong-key-or-not-a-database error. A refused open
//! gives no connection, so no row can be returned.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::master_key_item::master_key_item;
use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// Another master key for the trust domain `app`: the bytes 0x20 to 0x3f.
const OTHER_MASTER_KEY: [u8; 32] = [
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f,
];

#[test]
fn wrong_key_cannot_read_the_file() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let writing_vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let written = Store::open(app_data.path(), settings.clone(), &[], &writing_vault, &app)
        .expect("the store opens the module settings with its file key");
    written
        .connection()
        .execute_batch("CREATE TABLE entries (value TEXT NOT NULL);")
        .expect("the table is created");
    written
        .connection()
        .execute("INSERT INTO entries (value) VALUES (?1)", ["a written row"])
        .expect("the row is written");
    drop(written);
    let other_key_vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::with_item(
            BUNDLE_ID,
            ACCOUNT,
            master_key_item(&OTHER_MASTER_KEY),
        )),
        Arc::new(AwsLcRandomBytes),
    );

    let opened = Store::open(app_data.path(), settings, &[], &other_key_vault, &app);

    assert!(
        matches!(opened, Err(StoreError::WrongKey)),
        "opening with another file key must fail with the wrong-key-or-not-a-database error, got {opened:?}"
    );
}
