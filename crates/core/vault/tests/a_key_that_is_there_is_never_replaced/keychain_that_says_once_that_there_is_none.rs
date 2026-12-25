// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Keychain that says once that there is none" (vault): the keychain has the items of an
//! earlier vault and hides each the first time that it is read. The vault refuses to make the signing key
//! because it exists, gives the file key that the earlier vault gave, and both items stay.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument, VaultError};

use crate::earlier_keys::{both_items, earlier_keys, settings_key};
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// A keychain that says that there is no item the first time that each account is read. It adds as the
/// port does by default.
struct KeychainHiddenOnce {
    kept: Arc<MemoryKeychain>,
    asked: Mutex<BTreeSet<String>>,
}

impl KeychainStore for KeychainHiddenOnce {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let first_time = self
            .asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(account.to_owned());
        if first_time {
            return Ok(None);
        }
        self.kept.read(service, account)
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.kept.write(service, account, document)
    }
}

#[test]
fn keychain_that_says_once_that_there_is_none() {
    let earlier = earlier_keys().expect("the earlier vault makes both keys");
    let before = both_items(&earlier.keychain).expect("both items are there");
    let vault = notes_vault(Arc::new(KeychainHiddenOnce {
        kept: earlier.keychain.clone(),
        asked: Mutex::default(),
    }))
    .expect("the bundle id is valid");

    let made = vault.make_signing_key(&key_name("first").expect("the name is valid"));
    let given = settings_key(&vault);

    assert!(
        matches!(made, Err(VaultError::SigningKeyExists)),
        "the vault must say that the signing key exists, got {made:?}"
    );
    assert!(
        matches!(&given, Ok(key) if *key.expose_hex() == *earlier.file_key.expose_hex()),
        "the vault must give the file key that the earlier vault gave, got {given:?}"
    );
    // Compared without `assert_eq!` so a failure never prints a key.
    assert!(
        both_items(&earlier.keychain) == Some(before),
        "both items must stay as they were"
    );
}
