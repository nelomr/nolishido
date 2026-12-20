// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The vault as the store's `KeyProvider`.

use crate::adapters::Vault;
use crate::domain::{CipherFormatVersion, FileId, FileKey, FilesExist, TrustDomainId, VaultError};
use crate::ports::KeyProvider;
use crate::ports::sealed::Sealed;

impl Sealed for Vault {}

impl KeyProvider for Vault {
    fn file_key(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        files_exist: FilesExist,
    ) -> Result<FileKey, VaultError> {
        self.derive_file_key(domain, file, files_exist)
    }

    fn cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
    ) -> Result<Option<CipherFormatVersion>, VaultError> {
        self.read_cipher_format(domain, file)
    }

    fn record_cipher_format(
        &self,
        domain: &TrustDomainId,
        file: &FileId,
        version: CipherFormatVersion,
    ) -> Result<(), VaultError> {
        self.write_cipher_format(domain, file, version)
    }
}
