// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The signing keys of the vault: each made once, kept in a keychain item of its own and given out
//! only by an export.

use log::debug;
use zeroize::Zeroizing;

use super::log_refused;
use crate::adapters::Vault;
use crate::adapters::aws_lc_ed25519::{Ed25519Key, ed25519_public_key};
use crate::adapters::signing_key_item_json::{
    read_signing_key_item, read_signing_key_seed, write_signing_key_item,
};
use crate::domain::{KeychainError, SecretDocument, SigningKeyName, SigningKeySeed, VaultError};

#[cfg(test)]
mod tests;

impl Vault {
    /// Makes the signing key `name`, an Ed25519 key from 32 random bytes of the system, and gives its
    /// public key once the item was read back from the keychain. It never replaces a key, but for the case
    /// of Windows below.
    ///
    /// After any error, ask for the key with [`Vault::signing_public_key`] before making it again: it
    /// may have been kept. Make one `Vault` for each process, and run one process for each bundle id: on
    /// Windows, when two make the same key at once, one can be given a public key that belongs to no key.
    ///
    /// It may block for as long as a person takes to answer: macOS may ask for leave to use the
    /// keychain. Do not call it from an async task.
    ///
    /// # Errors
    ///
    /// [`VaultError::SigningKeyExists`] when there is already a key with this name,
    /// [`VaultError::CorruptKeychainItem`] when its item is not valid,
    /// [`VaultError::RandomUnavailable`] when there are no random bytes,
    /// [`VaultError::KeychainUnavailable`] when the keychain fails or does not keep the item, and
    /// [`VaultError::SigningFailed`] when no public key can be made.
    pub fn make_signing_key(&self, name: &SigningKeyName) -> Result<[u8; 32], VaultError> {
        let _item_guard = self.lock_item();
        if self.read_signing_key(name)?.is_some() {
            return Err(VaultError::SigningKeyExists);
        }
        let public_key = self.add_new_signing_key(name)?;
        match self.signing_public_key(name)? {
            Some(kept) if kept == public_key => {
                debug!("signing key made: {}", name.as_str());
                Ok(public_key)
            }
            Some(_) => Err(VaultError::SigningKeyExists),
            None => Err(log_refused(KeychainError::Unavailable).into()),
        }
    }

    /// The public key of the signing key `name`, `None` when there is no such key. It makes none.
    ///
    /// It may block for as long as a person takes to answer: macOS may ask for leave to use the
    /// keychain. Do not call it from an async task.
    ///
    /// # Errors
    ///
    /// [`VaultError::KeychainUnavailable`] when the keychain cannot be read, which does not mean that
    /// there is no key, [`VaultError::CorruptKeychainItem`] when its item is not valid, and
    /// [`VaultError::SigningFailed`] when no public key can be made.
    pub fn signing_public_key(
        &self,
        name: &SigningKeyName,
    ) -> Result<Option<[u8; 32]>, VaultError> {
        Ok(self.read_signing_key(name)?.map(|key| key.public_key()))
    }

    /// The Ed25519 signature (RFC 8032) of exactly `bytes`, with the signing key `name`.
    ///
    /// It signs any bytes and says nothing of what they are: the caller decides, so never let
    /// somebody else choose them.
    ///
    /// It may block for as long as a person takes to answer: macOS may ask for leave to use the
    /// keychain. Do not call it from an async task.
    ///
    /// # Errors
    ///
    /// [`VaultError::MissingSigningKey`] when there is no key with this name,
    /// [`VaultError::KeychainUnavailable`] when the keychain cannot be read,
    /// [`VaultError::CorruptKeychainItem`] when its item is not valid, and
    /// [`VaultError::SigningFailed`] when no public key or no signature can be made.
    pub fn sign(&self, name: &SigningKeyName, bytes: &[u8]) -> Result<[u8; 64], VaultError> {
        self.read_signing_key(name)?
            .ok_or(VaultError::MissingSigningKey)?
            .sign(bytes)
    }

    /// Gives the secret of the signing key `name`.
    ///
    /// Who has it can sign anything with the key, with no help of the vault and for ever: call it only
    /// when the person asks for it.
    ///
    /// Make the public key from it and compare it with the one that you noted, since the item may have
    /// been replaced. One [`VaultError::MissingSigningKey`] is not proof that the key is lost, since a
    /// keychain may say that there is none when it could not look.
    ///
    /// It may block for as long as a person takes to answer: macOS may ask for leave to use the
    /// keychain. Do not call it from an async task.
    ///
    /// # Errors
    ///
    /// [`VaultError::MissingSigningKey`] when there is no key with this name,
    /// [`VaultError::KeychainUnavailable`] when the keychain cannot be read,
    /// [`VaultError::CorruptKeychainItem`] when its item is not valid, and
    /// [`VaultError::SigningFailed`] when no public key can be made.
    pub fn export_signing_key(&self, name: &SigningKeyName) -> Result<SigningKeySeed, VaultError> {
        let document = self
            .signing_key_item(name)?
            .ok_or(VaultError::MissingSigningKey)?;
        let seed = read_signing_key_seed(&document, name)?;
        debug!("signing key exported: {}", name.as_str());
        Ok(seed)
    }

    /// The signing key `name`, checked, `None` when the keychain holds no item for it.
    fn read_signing_key(&self, name: &SigningKeyName) -> Result<Option<Ed25519Key>, VaultError> {
        self.signing_key_item(name)?
            .map(|document| read_signing_key_item(&document, name))
            .transpose()
    }

    /// The item of the signing key `name` as the keychain holds it, `None` when it holds none. One
    /// keychain read, no item lock: only [`Vault::make_signing_key`] writes, and it holds the lock
    /// around it.
    fn signing_key_item(
        &self,
        name: &SigningKeyName,
    ) -> Result<Option<SecretDocument>, VaultError> {
        Ok(self
            .keychain
            .read(self.bundle_id.as_str(), &signing_key_account(name))
            .map_err(log_refused)?)
    }

    /// Adds the item of a new random signing key `name` and gives its public key. It replaces no other
    /// item, but for the case of Windows that [`Vault::make_signing_key`] tells. The seed is wiped when
    /// it returns, before the item is read back.
    fn add_new_signing_key(&self, name: &SigningKeyName) -> Result<[u8; 32], VaultError> {
        let mut seed = Zeroizing::new([0_u8; 32]);
        self.random.fill(&mut seed)?;
        let public_key = ed25519_public_key(&seed)?;
        let document = write_signing_key_item(name, &seed, &public_key)?;
        self.keychain
            .add(
                self.bundle_id.as_str(),
                &signing_key_account(name),
                &document,
            )
            .map_err(|error| match log_refused(error) {
                KeychainError::ItemExists => VaultError::SigningKeyExists,
                error => error.into(),
            })?;
        Ok(public_key)
    }
}

/// The keychain account of the signing key `name`.
fn signing_key_account(name: &SigningKeyName) -> String {
    format!("signing-key.{}", name.as_str())
}
