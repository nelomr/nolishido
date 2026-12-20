// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File bytes hold no plaintext" (store, Q5): with a row holding a known marker text
//! written to the module `settings` of the trust domain `app` and the store closed, the raw bytes
//! of `app/settings.db` neither start with the plaintext SQLite header nor contain the marker text.
//! Before the connection is dropped, `PRAGMA wal_checkpoint(TRUNCATE)` moves every WAL frame into
//! the database file (a no-op outside WAL mode), and closing the last connection checkpoints again,
//! so no committed page is left only in a WAL file.

use std::fs;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The known marker text written in the row.
const MARKER: &str = "nolishido store plaintext marker";

/// The first 16 bytes of every plaintext SQLite database file.
const PLAINTEXT_HEADER: &[u8; 16] = b"SQLite format 3\0";

#[test]
fn file_bytes_hold_no_plaintext() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let written = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings with its file key");
    written
        .connection()
        .execute_batch("CREATE TABLE entries (value TEXT NOT NULL);")
        .expect("the table is created");
    written
        .connection()
        .execute("INSERT INTO entries (value) VALUES (?1)", [MARKER])
        .expect("the marker row is written");
    let busy = written
        .connection()
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            row.get::<_, i64>(0)
        })
        .expect("the checkpoint runs");
    assert_eq!(busy, 0, "the checkpoint must not be blocked");
    drop(written);

    let bytes = fs::read(app_data.path().join("app").join("settings.db"))
        .expect("app/settings.db is readable");

    // Checked without printing the bytes, so a failure does not dump the file.
    assert!(
        !bytes.starts_with(PLAINTEXT_HEADER),
        "app/settings.db must not start with the plaintext SQLite header"
    );
    assert!(
        !bytes
            .windows(MARKER.len())
            .any(|window| window == MARKER.as_bytes()),
        "app/settings.db must not contain the marker text"
    );
}
