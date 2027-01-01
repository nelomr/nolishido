// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::KeychainError;

/// Why the vault refuses a request. No variant holds key bytes or keychain item text.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum VaultError {
    /// The OS keychain failed; the vault never falls back to another storage.
    #[error(transparent)]
    KeychainUnavailable(#[from] KeychainError),
    /// The master key of a trust domain with existing files is missing from the keychain.
    #[error("the master key of a trust domain with existing files is missing from the keychain")]
    MissingMasterKey,
    /// The keychain item is not a valid vault document.
    #[error("the keychain item is not a valid vault document")]
    CorruptKeychainItem,
    /// Random bytes could not be generated.
    #[error("random bytes could not be generated")]
    RandomUnavailable,
    /// The file key could not be derived from the master key.
    #[error("the file key could not be derived from the master key")]
    KeyDerivationFailed,
    /// An id does not match its pattern.
    #[error("an id does not match its pattern")]
    InvalidId,
    /// There is a signing key with this name, and this call gave none: ask for its public key.
    #[error("there is already a signing key with this name")]
    SigningKeyExists,
    /// There is no signing key with this name, and none was made.
    #[error("there is no signing key with this name")]
    MissingSigningKey,
    /// The signing key could not be used: no public key or no signature could be made with it.
    #[error("the signing key could not be used")]
    SigningFailed,
    /// The signing key was not made with a short seed, so it has none to export.
    #[error("the signing key was not made with a short seed")]
    NoShortSeed,
}
