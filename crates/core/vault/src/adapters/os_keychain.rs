// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The OS keychain adapter of `KeychainStore`.

use std::collections::HashMap;
use std::sync::Arc;

use keyring_core::{CredentialStore, Entry, Error};
use zeroize::{Zeroize, Zeroizing};

use crate::domain::{KeychainError, SecretDocument};
use crate::ports::KeychainStore;

/// The OS keychain (macOS Keychain, Windows Credential Manager) behind the `os-keychain` feature.
///
/// The credential store of the platform is opened on each call with its default configuration
/// (opening it does not touch the keychain), so the adapter holds no state and `new()` cannot fail.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct OsKeychain;

impl OsKeychain {
    /// An adapter of the OS keychain of this machine.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl KeychainStore for OsKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let entry = entry(service, account)?;
        match entry.get_secret() {
            Ok(bytes) => Ok(Some(SecretDocument::new(Zeroizing::new(bytes)))),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(unavailable(error)),
        }
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        entry(service, account)?
            .set_secret(document.bytes())
            .map_err(unavailable)
    }
}

/// The entry of `service` and `account` in the platform store, built with the platform modifiers.
fn entry(service: &str, account: &str) -> Result<Entry, KeychainError> {
    let store = platform_store().map_err(unavailable)?;
    Entry::new_in_store_with_modifiers(&store, service, account, &platform_modifiers())
        .map_err(unavailable)
}

/// The macOS keychain store: the default configuration, the login keychain.
#[cfg(target_os = "macos")]
fn platform_store() -> keyring_core::Result<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = apple_native_keyring_store::keychain::Store::new()?;
    Ok(store)
}

/// The Windows Credential Manager store: the default configuration.
#[cfg(windows)]
fn platform_store() -> keyring_core::Result<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new()?;
    Ok(store)
}

/// No entry modifiers on macOS.
#[cfg(target_os = "macos")]
fn platform_modifiers() -> HashMap<&'static str, &'static str> {
    HashMap::new()
}

/// `Local` persistence on Windows: the store's default `Enterprise` persistence roams.
#[cfg(windows)]
fn platform_modifiers() -> HashMap<&'static str, &'static str> {
    HashMap::from([("persistence", "Local")])
}

/// The port error for any failure of the keychain. The secret bytes that `BadEncoding` and
/// `BadDataFormat` carry are zeroized, and no error is ever formatted: its text may hold a secret.
fn unavailable(error: Error) -> KeychainError {
    match error {
        Error::BadEncoding(mut bytes) | Error::BadDataFormat(mut bytes, _) => bytes.zeroize(),
        _ => {}
    }
    KeychainError::Unavailable
}
