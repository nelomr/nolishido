// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! In-memory `KeychainStore` fake keyed by (service, account), standing in for the OS keychain,
//! empty or pre-seeded with one item.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};
use zeroize::Zeroizing;

/// The (service, account) pair that names one keychain item.
type ItemName = (String, String);

/// The items of one keychain, each secret kept under its item name.
#[derive(Default)]
pub struct MemoryKeychain {
    items: Mutex<BTreeMap<ItemName, Zeroizing<Vec<u8>>>>,
}

impl MemoryKeychain {
    /// A keychain whose only item holds `secret` under `service` and `account`.
    pub fn with_item(service: &str, account: &str, secret: Zeroizing<Vec<u8>>) -> Self {
        Self {
            items: Mutex::new(BTreeMap::from([(
                (service.to_owned(), account.to_owned()),
                secret,
            )])),
        }
    }
}

impl KeychainStore for MemoryKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        Ok(self
            .items
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(service.to_owned(), account.to_owned()))
            .cloned()
            .map(SecretDocument::new))
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.items
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                (service.to_owned(), account.to_owned()),
                Zeroizing::new(document.bytes().to_vec()),
            );
        Ok(())
    }
}
