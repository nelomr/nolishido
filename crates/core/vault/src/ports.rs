// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Ports the vault depends on: the OS keychain, random bytes and the key provider the store reads.

use crate::domain::{
    CipherFormatVersion, FileId, FileKey, FilesExist, KeychainError, SecretDocument, TrustDomainId,
    VaultError,
};

/// The OS keychain, keyed by service and account. With the feature `os-keychain`, `OsKeychain`
/// implements it on macOS and Windows.
pub trait KeychainStore: Send + Sync {
    /// The secret stored under `service` and `account`, `None` when there is no item.
    ///
    /// A keychain that cannot be opened or read is an error, never `None`: the vault takes `None` as
    /// leave to make a key.
    ///
    /// # Errors
    ///
    /// [`KeychainError`] when the keychain cannot be read.
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError>;

    /// Stores `document` under `service` and `account`, replacing any previous secret.
    ///
    /// # Errors
    ///
    /// [`KeychainError`] when the keychain cannot be written.
    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError>;

    /// Stores `document` under `service` and `account` only when there is no item. It never replaces
    /// one.
    ///
    /// This default looks with [`read`](Self::read) and then calls [`write`](Self::write). It cannot see
    /// an item that another program makes between both, nor one that `read` does not show. Write your own
    /// when the storage can add without replacing.
    ///
    /// # Errors
    ///
    /// [`KeychainError::ItemExists`] when there is an item, and another [`KeychainError`] when the
    /// keychain cannot be read or written.
    fn add(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        match self.read(service, account)? {
            Some(_) => Err(KeychainError::ItemExists),
            None => self.write(service, account, document),
        }
    }
}

/// Private supertrait that seals [`KeyProvider`]: only types of this crate can implement it.
pub(crate) mod sealed {
    pub trait Sealed {}
}

/// Source of cryptographically secure random bytes.
pub(crate) trait RandomBytes: Send + Sync {
    /// Fills `buffer` with random bytes.
    ///
    /// # Errors
    ///
    /// [`VaultError::RandomUnavailable`] when the system cannot generate random bytes.
    fn fill(&self, buffer: &mut [u8; 32]) -> Result<(), VaultError>;
}

/// What the store asks of the vault: file keys and the recorded cipher format version of each file.
/// It never hands out a master key.
///
/// Sealed: only the vault implements it.
pub trait KeyProvider: sealed::Sealed + Send + Sync {
    /// The key of the file `file` of `domain`; `files_exist` tells whether the trust domain already
    /// has files, so a missing master key is told apart from a first run. [`FilesExist::No`] while
    /// there are files and the master key is missing makes a new master key, and those files never
    /// open again.
    ///
    /// # Errors
    ///
    /// [`VaultError`] when the keychain fails, its item is corrupt, the master key is missing while
    /// files exist or no random bytes are available.
    fn file_key(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        files_exist: FilesExist,
    ) -> Result<FileKey, VaultError>;

    /// The cipher format version recorded for `file` of `domain`, `None` when none was recorded. A
    /// trust domain with no keychain item gives `Ok(None)`.
    ///
    /// # Errors
    ///
    /// [`VaultError`] when the keychain fails or its item is corrupt.
    fn cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
    ) -> Result<Option<CipherFormatVersion>, VaultError>;

    /// Records `version` as the cipher format of `file` of `domain`.
    ///
    /// # Errors
    ///
    /// [`VaultError`] when the keychain fails or its item is corrupt, and
    /// [`VaultError::MissingMasterKey`] when the keychain holds no item for `domain`; nothing is
    /// written then.
    fn record_cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        version: CipherFormatVersion,
    ) -> Result<(), VaultError>;
}
