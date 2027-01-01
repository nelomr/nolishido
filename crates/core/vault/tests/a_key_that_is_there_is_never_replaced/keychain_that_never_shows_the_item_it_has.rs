// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Keychain that never shows the item it has" (vault): the keychain has the items of an earlier
//! vault, says at every read that there is none and refuses to add one that is there. The vault refuses to
//! make the signing key because it exists, answers the file key with the error of the keychain, and both
//! items stay.

use std::sync::Arc;

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument, VaultError};

use crate::earlier_keys::{both_items, earlier_keys, settings_key};
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// A keychain that says at every read that there is no item, and adds without replacing.
pub struct HiddenKeychain {
    pub kept: Arc<MemoryKeychain>,
}

impl KeychainStore for HiddenKeychain {
    fn read(
        &self,
        _service: &str,
        _account: &str,
    ) -> Result<Option<SecretDocument>, KeychainError> {
        Ok(None)
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.kept.write(service, account, document)
    }

    fn add(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        match self.kept.read(service, account)? {
            Some(_) => Err(KeychainError::ItemExists),
            None => self.kept.write(service, account, document),
        }
    }
}

#[test]
fn keychain_that_never_shows_the_item_it_has() {
    let earlier = earlier_keys().expect("the earlier vault makes both keys");
    let before = both_items(&earlier.keychain).expect("both items are there");
    let vault = notes_vault(Arc::new(HiddenKeychain {
        kept: earlier.keychain.clone(),
    }))
    .expect("the bundle id is valid");

    let made = vault.make_signing_key(&key_name("first").expect("the name is valid"));
    let given = settings_key(&vault);

    assert!(
        matches!(made, Err(VaultError::SigningKeyExists)),
        "the vault must say that the signing key exists, got {made:?}"
    );
    assert!(
        matches!(
            given,
            Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
        ),
        "the file key must end with the error of the keychain, got {given:?}"
    );
    // Compared without `assert_eq!` so a failure never prints a key.
    assert!(
        both_items(&earlier.keychain) == Some(before),
        "both items must stay as they were"
    );
}
