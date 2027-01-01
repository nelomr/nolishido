// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure vault rules: no I/O, no clock, no framework.

mod bundle_id;
mod cipher_format_version;
mod file_id;
mod file_key;
mod file_key_info;
mod files_exist;
mod id_pattern;
mod keychain_error;
mod master_key;
mod secret_document;
mod short_signing_key_seed;
mod signing_key_name;
mod signing_key_seed;
mod trust_domain_id;
mod vault_error;

pub use bundle_id::BundleId;
pub use cipher_format_version::CipherFormatVersion;
pub use file_id::FileId;
pub use file_key::FileKey;
pub(crate) use file_key_info::file_key_info;
pub use files_exist::FilesExist;
pub use keychain_error::KeychainError;
pub(crate) use master_key::MasterKey;
pub use secret_document::SecretDocument;
pub use short_signing_key_seed::ShortSigningKeySeed;
pub use signing_key_name::SigningKeyName;
pub use signing_key_seed::SigningKeySeed;
pub use trust_domain_id::TrustDomainId;
pub use vault_error::VaultError;
