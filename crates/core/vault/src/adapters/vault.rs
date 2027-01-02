// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The vault facade: master keys and signing keys in the keychain, and the file keys derived from a
//! master key.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use log::{debug, trace};
use zeroize::Zeroizing;

use crate::adapters::AwsLcRandomBytes;
use crate::adapters::hkdf_file_key::hkdf_file_key;
use crate::adapters::keychain_item_json::{KeychainItem, read_keychain_item, write_keychain_item};
use crate::domain::{
    BundleId, CipherFormatVersion, FileId, FileKey, FilesExist, KeychainError, MasterKey,
    TrustDomainId, VaultError, file_key_info,
};
use crate::ports::{KeychainStore, RandomBytes};

mod signing_keys;

/// Keeps one master key per trust domain and one signing key per name in the keychain under the app's
/// bundle id. Derives the file keys from the master key and signs with the signing key.
pub struct Vault {
    bundle_id: BundleId,
    keychain: Arc<dyn KeychainStore>,
    random: Arc<dyn RandomBytes>,
    item_lock: Mutex<()>,
}

impl Vault {
    /// A vault that stores its master keys and signing keys in `keychain` under `bundle_id`. Make one
    /// for each process, and run one process for each bundle id: on Windows, two that make the same key
    /// at the same time leave one of them with a key that is not kept, and what was made with it is lost.
    #[must_use]
    pub fn new(bundle_id: BundleId, keychain: Arc<dyn KeychainStore>) -> Self {
        Self {
            bundle_id,
            keychain,
            random: Arc::new(AwsLcRandomBytes),
            item_lock: Mutex::new(()),
        }
    }

    /// The key of the file `file` of `domain`, derived from the trust domain's master key.
    pub(super) fn derive_file_key(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        files_exist: FilesExist,
    ) -> Result<FileKey, VaultError> {
        let master_key = self.master_key(domain, files_exist)?;
        let file_key = hkdf_file_key(&master_key, &file_key_info(domain, file))?;
        trace!(
            "file key derived: trust domain {}, file {}",
            domain.as_str(),
            file.as_str()
        );
        Ok(file_key)
    }

    /// The cipher format version recorded for the file `file` of `domain`, `None` when the trust
    /// domain's keychain item holds no record for it or the keychain holds no item for the trust
    /// domain. One keychain read, no item lock: a read racing a record sees the item before or
    /// after it.
    pub(super) fn read_cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
    ) -> Result<Option<CipherFormatVersion>, VaultError> {
        Ok(self
            .read_item(&master_key_account(domain))?
            .and_then(|item| item.files.get(file.as_str()).copied())
            .map(CipherFormatVersion::new))
    }

    /// Records `version` as the cipher format version of the file `file` of `domain`, replacing any
    /// earlier record, by rewriting the trust domain's keychain item under the item lock. A trust
    /// domain with no item is refused with `MissingMasterKey` and nothing is written.
    pub(super) fn write_cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        version: CipherFormatVersion,
    ) -> Result<(), VaultError> {
        let _item_guard = self.lock_item();
        let account = master_key_account(domain);
        let mut item = self
            .read_item(&account)?
            .ok_or(VaultError::MissingMasterKey)?;
        item.files.insert(file.as_str().to_owned(), version.get());
        self.write_item(&account, &item)
    }

    /// The master key of `domain`: read from its keychain item, or, when the keychain holds no item
    /// for it, created and stored if no file of `domain` exists and refused if one does. The
    /// read-create-write runs under the item lock.
    fn master_key(
        &self,
        domain: &TrustDomainId,
        files_exist: FilesExist,
    ) -> Result<MasterKey, VaultError> {
        let _item_guard = self.lock_item();
        let account = master_key_account(domain);
        match self.read_item(&account)? {
            Some(item) => Ok(item.master_key),
            None => match files_exist {
                FilesExist::No => self.create_master_key(domain, &account),
                FilesExist::Yes => Err(VaultError::MissingMasterKey),
            },
        }
    }

    /// A new random master key, added with an empty file list as the keychain item of `account`. When the
    /// item proves to be there, it is read once more and its master key is used.
    fn create_master_key(
        &self,
        domain: &TrustDomainId,
        account: &str,
    ) -> Result<MasterKey, VaultError> {
        let mut generated = Zeroizing::new([0_u8; 32]);
        self.random.fill(generated.as_mut_slice())?;
        let item = KeychainItem {
            master_key: MasterKey::new(generated),
            files: BTreeMap::new(),
        };
        let document = write_keychain_item(&item)?;
        match self
            .keychain
            .add(self.bundle_id.as_str(), account, &document)
            .map_err(log_refused)
        {
            Ok(()) => {
                debug!("master key created: trust domain {}", domain.as_str());
                Ok(item.master_key)
            }
            Err(KeychainError::ItemExists) => self
                .read_item(account)?
                .map(|kept| kept.master_key)
                .ok_or_else(|| log_refused(KeychainError::Unavailable).into()),
            Err(error) => Err(error.into()),
        }
    }

    /// The keychain item of `account`, `None` when the keychain holds none. Takes no lock: callers
    /// that rewrite the item hold the item lock around it.
    fn read_item(&self, account: &str) -> Result<Option<KeychainItem>, VaultError> {
        self.keychain
            .read(self.bundle_id.as_str(), account)
            .map_err(log_refused)?
            .map(|document| read_keychain_item(&document))
            .transpose()
    }

    /// Stores `item` as the keychain item of `account`.
    fn write_item(&self, account: &str, item: &KeychainItem) -> Result<(), VaultError> {
        let document = write_keychain_item(item)?;
        self.keychain
            .write(self.bundle_id.as_str(), account, &document)
            .map_err(log_refused)?;
        Ok(())
    }

    /// The item lock, which serialises each read-create-write of a keychain item. A poisoned
    /// lock is recovered: it guards no data.
    fn lock_item(&self) -> MutexGuard<'_, ()> {
        self.item_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// The keychain account of the master key of `domain`.
fn master_key_account(domain: &TrustDomainId) -> String {
    format!("master-key.{}", domain.as_str())
}

/// Logs why the keychain refused a request, by its `Display` alone, and hands the error on.
fn log_refused(error: KeychainError) -> KeychainError {
    debug!("keychain refused: {error}");
    error
}
