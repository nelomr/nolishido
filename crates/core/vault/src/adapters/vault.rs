// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The vault facade: master keys in the keychain and the file keys derived from them.

use std::sync::{Arc, Mutex, PoisonError};

use zeroize::Zeroizing;

use crate::adapters::hkdf_file_key::hkdf_file_key;
use crate::adapters::keychain_item_json::{read_keychain_item, write_keychain_item};
use crate::domain::{
    BundleId, FileId, FileKey, FilesExist, MasterKey, TrustDomainId, VaultError, file_key_info,
};
use crate::ports::{KeychainStore, RandomBytes};

/// Keeps one master key per trust domain in the keychain under the app's bundle id and derives the
/// file keys from it.
pub struct Vault {
    bundle_id: BundleId,
    keychain: Arc<dyn KeychainStore>,
    random: Arc<dyn RandomBytes>,
    item_lock: Mutex<()>,
}

impl Vault {
    /// A vault that stores its master keys in `keychain` under `bundle_id` and draws new ones from
    /// `random`.
    #[must_use]
    pub fn new(
        bundle_id: BundleId,
        keychain: Arc<dyn KeychainStore>,
        random: Arc<dyn RandomBytes>,
    ) -> Self {
        Self {
            bundle_id,
            keychain,
            random,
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
        hkdf_file_key(&master_key, &file_key_info(domain, file))
    }

    /// The master key of `domain`: read from its keychain item, or, when the keychain holds no item
    /// for it, created and stored if no file of `domain` exists and refused if one does (Q5). The
    /// read-create-write runs under the item lock.
    fn master_key(
        &self,
        domain: &TrustDomainId,
        files_exist: FilesExist,
    ) -> Result<MasterKey, VaultError> {
        let _item_guard = self
            .item_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let account = master_key_account(domain);
        match self.keychain.read(self.bundle_id.as_str(), &account)? {
            Some(document) => read_keychain_item(&document),
            None => match files_exist {
                FilesExist::No => self.create_master_key(&account),
                FilesExist::Yes => Err(VaultError::MissingMasterKey),
            },
        }
    }

    /// A new random master key, stored in the keychain item of `account`.
    fn create_master_key(&self, account: &str) -> Result<MasterKey, VaultError> {
        let mut generated = Zeroizing::new([0_u8; 32]);
        self.random.fill(&mut generated)?;
        let master_key = MasterKey::new(generated);
        let document = write_keychain_item(&master_key)?;
        self.keychain
            .write(self.bundle_id.as_str(), account, &document)?;
        Ok(master_key)
    }
}

/// The keychain account of the master key of `domain`.
fn master_key_account(domain: &TrustDomainId) -> String {
    format!("master-key.{}", domain.as_str())
}
