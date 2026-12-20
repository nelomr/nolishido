// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The flow of the scenario: the module `settings` created and migrated through a vault with a
//! fresh keychain, closed, reopened, and then opened through a second vault whose keychain holds
//! another master key. It returns the four keys that must never reach a log.

use std::path::Path;
use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};

use crate::hex_bytes::hex_bytes;
use crate::master_key_item::master_key_item;
use crate::memory_keychain::MemoryKeychain;
use crate::stored_master_key::stored_master_key;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// One trivial migration, so the runner logs a position.
const MIGRATIONS: &[Migration] = &[Migration {
    sql: "CREATE TABLE entries (value TEXT NOT NULL);",
}];

/// Another master key for the trust domain `app`: the bytes 0x20 to 0x3f.
const OTHER_MASTER_KEY: [u8; 32] = [
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f,
];

/// A key that must not be logged, named for the failure message.
pub struct SecretKey {
    pub name: &'static str,
    pub bytes: Vec<u8>,
}

/// Runs the flow in `app_data` and returns both master keys and both file keys.
pub fn run(app_data: &Path) -> Result<Vec<SecretKey>, String> {
    let app = TrustDomainId::new("app".to_owned()).map_err(|error| error.to_string())?;
    let settings = ModuleName::new("settings").map_err(|error| error.to_string())?;
    let keychain = Arc::new(MemoryKeychain::default());
    let vault = new_vault(keychain.clone())?;
    open_and_close(app_data, &settings, &vault, &app)?;
    open_and_close(app_data, &settings, &vault, &app)?;
    let master_key = stored_master_key(&keychain, BUNDLE_ID, ACCOUNT)?;
    let other_vault = new_vault(Arc::new(MemoryKeychain::with_item(
        BUNDLE_ID,
        ACCOUNT,
        master_key_item(&OTHER_MASTER_KEY),
    )))?;
    refuse_open(app_data, &settings, &other_vault, &app)?;
    Ok(vec![
        SecretKey {
            name: "master key",
            bytes: master_key,
        },
        SecretKey {
            name: "other master key",
            bytes: OTHER_MASTER_KEY.to_vec(),
        },
        SecretKey {
            name: "file key",
            bytes: file_key_bytes(&vault, &app)?,
        },
        SecretKey {
            name: "other file key",
            bytes: file_key_bytes(&other_vault, &app)?,
        },
    ])
}

/// A vault over `keychain` with the real random bytes.
fn new_vault(keychain: Arc<MemoryKeychain>) -> Result<Vault, String> {
    let bundle_id = BundleId::new(BUNDLE_ID.to_owned()).map_err(|error| error.to_string())?;
    Ok(Vault::new(bundle_id, keychain, Arc::new(AwsLcRandomBytes)))
}

/// Opens the module and drops the connection.
fn open_and_close(
    app_data: &Path,
    module: &ModuleName,
    vault: &Vault,
    domain: &TrustDomainId,
) -> Result<(), String> {
    let opened = Store::open(app_data, module.clone(), MIGRATIONS, vault, domain)
        .map_err(|error| error.to_string())?;
    drop(opened);
    Ok(())
}

/// Opens the module through a vault holding the wrong key, which must be refused as such.
fn refuse_open(
    app_data: &Path,
    module: &ModuleName,
    vault: &Vault,
    domain: &TrustDomainId,
) -> Result<(), String> {
    match Store::open(app_data, module.clone(), MIGRATIONS, vault, domain) {
        Err(StoreError::WrongKey) => Ok(()),
        other => Err(format!(
            "opening with another key must be refused as a wrong key, got {other:?}"
        )),
    }
}

/// The 32 bytes of the key of the file `settings` that `vault` derives for `domain`.
fn file_key_bytes(vault: &Vault, domain: &TrustDomainId) -> Result<Vec<u8>, String> {
    let file = FileId::new("settings".to_owned()).map_err(|error| error.to_string())?;
    let key = vault
        .file_key(domain, &file, FilesExist::Yes)
        .map_err(|error| error.to_string())?;
    hex_bytes(&key.expose_hex())
}
