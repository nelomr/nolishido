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
use crate::adapters::short_seed_key::fill_short_seed_key;
use crate::adapters::signing_key_item_json::{
    KeptSeed, read_short_seed, read_signing_key_item, read_signing_key_seed, write_signing_key_item,
};
use crate::domain::{
    KeychainError, SecretDocument, ShortSigningKeySeed, SigningKeyName, SigningKeySeed, VaultError,
};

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
        self.make_once(name, Self::add_new_signing_key)
    }

    /// Makes the signing key `name` with a short seed, and gives its public key.
    ///
    /// The short seed is 16 random bytes of the system, and the private key is the first half of their
    /// SHA-512. Use it only when another program has to open the key from those bytes, which
    /// [`Vault::export_short_seed`] gives. All that [`Vault::make_signing_key`] says holds here too.
    ///
    /// # Errors
    ///
    /// Those of [`Vault::make_signing_key`]. A key with this name, made with a short seed or not, is
    /// [`VaultError::SigningKeyExists`].
    pub fn make_signing_key_with_short_seed(
        &self,
        name: &SigningKeyName,
    ) -> Result<[u8; 32], VaultError> {
        self.make_once(name, Self::add_new_short_seed)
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

    /// Gives the secret of the signing key `name`: the 32 bytes from which RFC 8032 makes it. For a key
    /// with a short seed they are the first half of its SHA-512, and there is no way back from them:
    /// [`Vault::export_short_seed`] gives the short seed.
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
        self.exported(name, read_signing_key_seed)
    }

    /// Gives the short seed of the signing key `name`.
    ///
    /// Who has it has the key: all that [`Vault::export_signing_key`] says holds here too.
    ///
    /// # Errors
    ///
    /// [`VaultError::NoShortSeed`] when the key was not made with a short seed, and those of
    /// [`Vault::export_signing_key`].
    pub fn export_short_seed(
        &self,
        name: &SigningKeyName,
    ) -> Result<ShortSigningKeySeed, VaultError> {
        self.exported(name, read_short_seed)
    }

    /// Makes the signing key `name` with `add_new`, which adds its item and gives its public key, and
    /// gives that public key once the item was read back. It refuses when there is a key already. All of
    /// it runs under the item lock.
    fn make_once(
        &self,
        name: &SigningKeyName,
        add_new: fn(&Self, &SigningKeyName) -> Result<[u8; 32], VaultError>,
    ) -> Result<[u8; 32], VaultError> {
        let _item_guard = self.lock_item();
        if self.read_signing_key(name)?.is_some() {
            return Err(VaultError::SigningKeyExists);
        }
        let public_key = add_new(self, name)?;
        match self.signing_public_key(name)? {
            Some(kept) if kept == public_key => {
                debug!("signing key made: {}", name.as_str());
                Ok(public_key)
            }
            Some(_) => Err(VaultError::SigningKeyExists),
            None => Err(log_refused(KeychainError::Unavailable).into()),
        }
    }

    /// The secret that `read` takes from the item of the signing key `name`. It logs the export, with
    /// the name alone.
    fn exported<Secret>(
        &self,
        name: &SigningKeyName,
        read: fn(&SecretDocument, &SigningKeyName) -> Result<Secret, VaultError>,
    ) -> Result<Secret, VaultError> {
        let document = self
            .signing_key_item(name)?
            .ok_or(VaultError::MissingSigningKey)?;
        let secret = read(&document, name)?;
        debug!("signing key exported: {}", name.as_str());
        Ok(secret)
    }

    /// The signing key `name`, checked, `None` when the keychain holds no item for it.
    fn read_signing_key(&self, name: &SigningKeyName) -> Result<Option<Ed25519Key>, VaultError> {
        self.signing_key_item(name)?
            .map(|document| read_signing_key_item(&document, name))
            .transpose()
    }

    /// The item of the signing key `name` as the keychain holds it, `None` when it holds none. One
    /// keychain read, no item lock: only [`Vault::make_once`] writes, and it holds the lock around
    /// it.
    fn signing_key_item(
        &self,
        name: &SigningKeyName,
    ) -> Result<Option<SecretDocument>, VaultError> {
        Ok(self
            .keychain
            .read(self.bundle_id.as_str(), &signing_key_account(name))
            .map_err(log_refused)?)
    }

    /// Adds the item of a new signing key `name` from 32 random bytes and gives its public key. The seed
    /// is wiped when it returns, before the item is read back.
    fn add_new_signing_key(&self, name: &SigningKeyName) -> Result<[u8; 32], VaultError> {
        let mut seed = Zeroizing::new([0_u8; 32]);
        self.random.fill(seed.as_mut_slice())?;
        let public_key = ed25519_public_key(&seed)?;
        let document = write_signing_key_item(name, KeptSeed::Long(&seed), &public_key)?;
        self.add_item(name, &document)?;
        Ok(public_key)
    }

    /// Adds the item of a new signing key `name` with a short seed of 16 random bytes and gives its public
    /// key. The short seed and the key are wiped when it returns, before the item is read back.
    fn add_new_short_seed(&self, name: &SigningKeyName) -> Result<[u8; 32], VaultError> {
        let mut short_seed = Zeroizing::new([0_u8; 16]);
        self.random.fill(short_seed.as_mut_slice())?;
        let mut key = Zeroizing::new([0_u8; 32]);
        fill_short_seed_key(&short_seed, &mut key);
        let public_key = ed25519_public_key(&key)?;
        let document = write_signing_key_item(name, KeptSeed::Short(&short_seed), &public_key)?;
        self.add_item(name, &document)?;
        Ok(public_key)
    }

    /// Adds `document` as the item of the signing key `name`. It replaces no other item, but for the case
    /// of Windows that [`Vault::make_signing_key`] tells.
    fn add_item(&self, name: &SigningKeyName, document: &SecretDocument) -> Result<(), VaultError> {
        self.keychain
            .add(
                self.bundle_id.as_str(),
                &signing_key_account(name),
                document,
            )
            .map_err(|error| match log_refused(error) {
                KeychainError::ItemExists => VaultError::SigningKeyExists,
                error => error.into(),
            })
    }
}

/// The keychain account of the signing key `name`.
fn signing_key_account(name: &SigningKeyName) -> String {
    format!("signing-key.{}", name.as_str())
}
