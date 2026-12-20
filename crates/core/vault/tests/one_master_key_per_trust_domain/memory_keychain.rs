// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! In-memory `KeychainStore` fake keyed by (service, account), standing in for the OS keychain.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};
use zeroize::Zeroizing;

/// The (service, account) pair that names one keychain item.
pub type ItemName = (String, String);

/// The items of one keychain, each secret kept under its item name, and the number of writes
/// made to it.
#[derive(Default)]
pub struct MemoryKeychain {
    items: Mutex<BTreeMap<ItemName, Zeroizing<Vec<u8>>>>,
    writes: AtomicUsize,
}

impl MemoryKeychain {
    /// The number of writes made so far, each one creating or rewriting an item.
    pub fn write_count(&self) -> usize {
        self.writes.load(Ordering::SeqCst)
    }

    /// The (service, account) pair of every stored item.
    pub fn item_names(&self) -> Vec<ItemName> {
        self.items
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .keys()
            .cloned()
            .collect()
    }

    /// The secret stored under `service` and `account`, `None` when there is no item.
    pub fn secret(&self, service: &str, account: &str) -> Option<Zeroizing<Vec<u8>>> {
        self.items
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(service.to_owned(), account.to_owned()))
            .cloned()
    }
}

impl KeychainStore for MemoryKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        Ok(self.secret(service, account).map(SecretDocument::new))
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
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
