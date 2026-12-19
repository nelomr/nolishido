// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Master keys in the OS keychain and file key derivation behind a `KeyProvider` port.

mod domain;
mod ports;

pub use domain::{
    CipherFormatVersion, FileId, FileKey, FilesExist, KeychainError, SecretDocument, TrustDomainId,
    VaultError,
};
pub use ports::{KeyProvider, KeychainStore, RandomBytes};
