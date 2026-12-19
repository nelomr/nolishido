// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure vault rules: no I/O, no clock, no framework.

mod cipher_format_version;
mod file_id;
mod file_key;
mod files_exist;
mod keychain_error;
mod secret_document;
mod trust_domain_id;
mod vault_error;

pub use cipher_format_version::CipherFormatVersion;
pub use file_id::FileId;
pub use file_key::FileKey;
pub use files_exist::FilesExist;
pub use keychain_error::KeychainError;
pub use secret_document::SecretDocument;
pub use trust_domain_id::TrustDomainId;
pub use vault_error::VaultError;
