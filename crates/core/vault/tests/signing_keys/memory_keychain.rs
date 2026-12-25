// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! In-memory `KeychainStore` fake keyed by (service, account), standing in for the OS keychain. It
//! counts its writes.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};
use zeroize::Zeroizing;

use crate::notes_vault::BUNDLE_ID;

/// The (service, account) pair that names one keychain item.
pub type ItemName = (String, String);

/// The items of one keychain, each text kept under its item name.
pub struct MemoryKeychain {
    items: Mutex<BTreeMap<ItemName, String>>,
    /// How many times an item was made or replaced through the port.
    pub writes: AtomicUsize,
}

impl MemoryKeychain {
    /// A keychain that has `items`, pairs of an account of [`BUNDLE_ID`] and its text.
    pub fn with_items(items: &[(&str, String)]) -> Self {
        let named = items
            .iter()
            .map(|(account, text)| (item_name(BUNDLE_ID, account), text.clone()))
            .collect();
        Self {
            items: Mutex::new(named),
            writes: AtomicUsize::new(0),
        }
    }

    /// A copy of every item.
    pub fn items(&self) -> BTreeMap<ItemName, String> {
        self.items
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The text of the item `account` of [`BUNDLE_ID`], `None` when there is no such item.
    pub fn text(&self, account: &str) -> Option<String> {
        self.items().remove(&item_name(BUNDLE_ID, account))
    }
}

impl KeychainStore for MemoryKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        Ok(self
            .items()
            .remove(&item_name(service, account))
            .map(|text| SecretDocument::new(Zeroizing::new(text.into_bytes()))))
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
                item_name(service, account),
                String::from_utf8_lossy(document.bytes()).into_owned(),
            );
        Ok(())
    }
}

/// The name of the item of `service` and `account`.
fn item_name(service: &str, account: &str) -> ItemName {
    (service.to_owned(), account.to_owned())
}
