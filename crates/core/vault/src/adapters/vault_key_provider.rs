// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The vault as the store's `KeyProvider`.

use crate::adapters::Vault;
use crate::domain::{
    CipherFormatVersion, FileId, FileKey, FilesExist, KeychainError, TrustDomainId, VaultError,
};
use crate::ports::KeyProvider;

impl KeyProvider for Vault {
    fn file_key(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        files_exist: FilesExist,
    ) -> Result<FileKey, VaultError> {
        self.derive_file_key(domain, file, files_exist)
    }

    /// Fails closed until the cipher format record lands.
    fn cipher_format(
        &self,
        _domain: &TrustDomainId,
        _file: &FileId,
    ) -> Result<Option<CipherFormatVersion>, VaultError> {
        Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
    }

    /// Fails closed until the cipher format record lands.
    fn record_cipher_format(
        &self,
        _domain: &TrustDomainId,
        _file: &FileId,
        _version: CipherFormatVersion,
    ) -> Result<(), VaultError> {
        Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
    }
}
