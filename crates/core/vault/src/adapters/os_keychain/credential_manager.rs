// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `KeychainStore` over the Credential Manager of Windows, through `keyring-core`.

use std::collections::HashMap;
use std::sync::Arc;

use keyring_core::{CredentialStore, Entry, Error};
use zeroize::{Zeroize, Zeroizing};

use super::OsKeychain;
use crate::domain::{KeychainError, SecretDocument};
use crate::ports::KeychainStore;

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

/// The Windows Credential Manager store: the default configuration.
fn platform_store() -> keyring_core::Result<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new()?;
    Ok(store)
}

/// `Local` persistence on Windows: the store's default `Enterprise` persistence roams.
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
