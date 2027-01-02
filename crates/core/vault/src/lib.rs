// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Master and signing keys in the OS keychain, and file key derivation behind a `KeyProvider` port.

mod adapters;
mod domain;
mod ports;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

#[cfg(all(feature = "os-keychain", any(target_os = "macos", windows)))]
pub use adapters::OsKeychain;
pub use adapters::Vault;
pub use domain::{
    BundleId, CipherFormatVersion, FileId, FileKey, FilesExist, KeychainError, SecretDocument,
    ShortSigningKeySeed, SigningKeyName, SigningKeySeed, TrustDomainId, VaultError,
};
pub use ports::{KeyProvider, KeychainStore};
