// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keys that an earlier vault made: the signing key `first` and the master key of the trust domain
//! `app`.

use std::sync::Arc;

use nolishido_vault::{FileId, FileKey, FilesExist, KeyProvider, TrustDomainId, Vault, VaultError};

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// A keychain with the items of both keys, and the file key that the vault that made them gave.
pub struct EarlierKeys {
    pub keychain: Arc<MemoryKeychain>,
    pub file_key: FileKey,
}

/// Makes both keys with a vault of its own.
pub fn earlier_keys() -> Result<EarlierKeys, VaultError> {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone())?;
    vault.make_signing_key(&key_name("first")?)?;
    let file_key = settings_key(&vault)?;
    Ok(EarlierKeys { keychain, file_key })
}

/// The file key of `settings` in the trust domain `app`, asked for with no file there.
pub fn settings_key(vault: &Vault) -> Result<FileKey, VaultError> {
    vault.file_key(
        &TrustDomainId::new("app".to_owned())?,
        &FileId::new("settings".to_owned())?,
        FilesExist::No,
    )
}

/// The texts of the items of both keys, `None` when one is not there.
pub fn both_items(keychain: &MemoryKeychain) -> Option<[String; 2]> {
    Some([
        keychain.text("signing-key.first")?,
        keychain.text("master-key.app")?,
    ])
}
