// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "The 4.x fixture reads back its rows" (store, Q1, G46, G56): the committed `SQLCipher` 4.x
//! fixture is copied to `<dir>/app/settings.db`, the in-memory keychain holds the item of its recorded
//! test master key (base64 derived from the JSON's hex, one source of truth), and the store opens it
//! with the real `Vault` and one migration (`CREATE TABLE entries`) that the runner skips at
//! `user_version` 1: every recorded row reads back in insert order and `user_version` is 1.

use std::path::Path;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_store::rusqlite::Connection;
use nolishido_store::{Migration, ModuleName, Store};
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, KeychainStore, SecretDocument, TrustDomainId, Vault,
};
use serde_json::Value;
use zeroize::Zeroizing;

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The cipher format version the fixture's file records in the keychain item (`SQLCipher` 4).
const CIPHER_FORMAT_VERSION: u16 = 4;

/// The fixture's one migration: its SQL is the fixture's own table, already applied at
/// `user_version` 1, so the runner skips it (a re-run would fail on the existing table).
const MIGRATIONS: &[Migration] = &[Migration {
    sql: "CREATE TABLE entries(value TEXT NOT NULL);",
}];

const FIXTURE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// What `sqlcipher-4.json` records about the fixture.
struct Record {
    master_key_hex: String,
    trust_domain_id: String,
    file_id: String,
    user_version: i64,
    rows: Vec<String>,
}

fn text_of(json: &Value, member: &str) -> Result<String, String> {
    json.get(member)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("the fixture record has no text member {member}"))
}

fn rows_in(json: &Value) -> Result<Vec<String>, String> {
    json.get("rows")
        .and_then(Value::as_array)
        .ok_or_else(|| "the fixture record has no rows list".to_owned())?
        .iter()
        .map(|row| {
            row.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "a recorded row is not text".to_owned())
        })
        .collect()
}

fn read_record() -> Result<Record, String> {
    let path = Path::new(FIXTURE_DIR).join("sqlcipher-4.json");
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let json: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    Ok(Record {
        master_key_hex: text_of(&json, "master_key_hex")?,
        trust_domain_id: text_of(&json, "trust_domain_id")?,
        file_id: text_of(&json, "file_id")?,
        user_version: json
            .get("user_version")
            .and_then(Value::as_i64)
            .ok_or("the fixture record has no numeric user_version")?,
        rows: rows_in(&json)?,
    })
}

fn bytes_of_hex(hex: &str) -> Result<Vec<u8>, String> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digits = std::str::from_utf8(pair).map_err(|error| error.to_string())?;
            u8::from_str_radix(digits, 16).map_err(|error| error.to_string())
        })
        .collect()
}

/// The keychain item document of the recorded master key, as the vault writes it.
fn item_document(record: &Record) -> Result<SecretDocument, String> {
    let master_key = STANDARD.encode(bytes_of_hex(&record.master_key_hex)?);
    let item = serde_json::json!({
        "v": 1,
        "master_key": master_key,
        "files": { record.file_id.as_str(): CIPHER_FORMAT_VERSION },
    });
    Ok(SecretDocument::new(Zeroizing::new(
        item.to_string().into_bytes(),
    )))
}

fn user_version_of(connection: &Connection) -> Result<i64, String> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| error.to_string())
}

fn rows_of(connection: &Connection) -> Result<Vec<String>, String> {
    let mut statement = connection
        .prepare("SELECT value FROM entries ORDER BY rowid")
        .map_err(|error| error.to_string())?;
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .and_then(Iterator::collect)
        .map_err(|error| error.to_string())
}

#[test]
fn the_4x_fixture_reads_back_its_rows() {
    let record = read_record().expect("the fixture record is readable");
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let domain_dir = app_data.path().join(&record.trust_domain_id);
    std::fs::create_dir(&domain_dir).expect("the trust domain directory is created");
    std::fs::copy(
        Path::new(FIXTURE_DIR).join("sqlcipher-4.db"),
        domain_dir.join(format!("{}.db", record.file_id)),
    )
    .expect("the fixture is copied to its module file");
    let keychain = MemoryKeychain::default();
    keychain
        .write(
            BUNDLE_ID,
            &format!("master-key.{}", record.trust_domain_id),
            &item_document(&record).expect("the keychain item is built"),
        )
        .expect("the item of the recorded master key is stored");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(keychain),
        Arc::new(AwsLcRandomBytes),
    );
    let domain =
        TrustDomainId::new(record.trust_domain_id.clone()).expect("the trust domain id is valid");
    let module = ModuleName::new(&record.file_id).expect("the module name is valid");

    let opened = Store::open(app_data.path(), module, MIGRATIONS, &vault, &domain)
        .expect("the store opens the 4.x fixture with the recorded master key");

    assert_eq!(
        rows_of(opened.connection()),
        Ok(record.rows),
        "every recorded row must read back in insert order"
    );
    assert_eq!(
        user_version_of(opened.connection()),
        Ok(record.user_version),
        "user_version must be the recorded one"
    );
}
