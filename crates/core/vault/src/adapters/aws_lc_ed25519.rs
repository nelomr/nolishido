// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Ed25519 (RFC 8032) through `aws-lc-rs`: the public key that a seed gives, and the key that signs.

use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _};

use crate::domain::VaultError;

/// The public key that `seed` gives.
///
/// # Errors
///
/// [`VaultError::SigningFailed`] when the library makes no key from `seed`.
pub(crate) fn ed25519_public_key(seed: &[u8; 32]) -> Result<[u8; 32], VaultError> {
    Ed25519KeyPair::from_seed_unchecked(seed)
        .ok()
        .and_then(|pair| pair.public_key().as_ref().try_into().ok())
        .ok_or(VaultError::SigningFailed)
}

/// A key whose public key is that of its seed. The seed is only in the memory of AWS-LC, which wipes
/// it when it frees it. No `Debug`: it holds the secret.
pub(crate) struct Ed25519Key {
    pair: Ed25519KeyPair,
    public_key: [u8; 32],
}

impl Ed25519Key {
    /// The key of `seed`, when `public_key` is its public key.
    ///
    /// # Errors
    ///
    /// [`VaultError::CorruptKeychainItem`] when `public_key` is not that of `seed`, and
    /// [`VaultError::SigningFailed`] when the library makes no key from `seed`.
    pub(crate) fn new(seed: &[u8; 32], public_key: [u8; 32]) -> Result<Self, VaultError> {
        match Ed25519KeyPair::from_seed_and_public_key(seed, &public_key) {
            Ok(pair) => Ok(Self { pair, public_key }),
            // The library gives one error for both, so the seed is tried alone.
            Err(_) => Err(ed25519_public_key(seed)
                .err()
                .unwrap_or(VaultError::CorruptKeychainItem)),
        }
    }

    /// The public key.
    pub(crate) fn public_key(&self) -> [u8; 32] {
        self.public_key
    }

    /// The signature of exactly `bytes`.
    ///
    /// # Errors
    ///
    /// [`VaultError::SigningFailed`] when the library makes no signature.
    pub(crate) fn sign(&self, bytes: &[u8]) -> Result<[u8; 64], VaultError> {
        self.pair
            .try_sign(bytes)
            .ok()
            .and_then(|signature| signature.as_ref().try_into().ok())
            .ok_or(VaultError::SigningFailed)
    }
}
