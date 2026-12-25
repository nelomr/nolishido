// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Keychain that keeps something else" (vault): a keychain takes the write of the key `first`
//! and then has no item, or has that of a known key. The vault answers with the error of the keychain
//! and with the error that the key exists, and gives no public key.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument, VaultError};
use zeroize::Zeroizing;

use crate::known_item::known_item;
use crate::notes_vault::{key_name, notes_vault};

/// A keychain that is empty until its first write, and then has `kept` and not what was written.
struct OtherItemKeychain {
    written: AtomicBool,
    kept: Option<String>,
}

impl KeychainStore for OtherItemKeychain {
    fn read(
        &self,
        _service: &str,
        _account: &str,
    ) -> Result<Option<SecretDocument>, KeychainError> {
        let kept = self
            .written
            .load(Ordering::SeqCst)
            .then(|| self.kept.clone())
            .flatten();
        Ok(kept.map(|text| SecretDocument::new(Zeroizing::new(text.into_bytes()))))
    }

    fn write(
        &self,
        _service: &str,
        _account: &str,
        _document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.written.store(true, Ordering::SeqCst);
        Ok(())
    }
}

/// What the vault answers when it makes the key `first` in a keychain that then has `kept`.
fn made_in_a_keychain_that_keeps(kept: Option<String>) -> Result<[u8; 32], VaultError> {
    let keychain = OtherItemKeychain {
        written: AtomicBool::new(false),
        kept,
    };
    notes_vault(Arc::new(keychain))?.make_signing_key(&key_name("first")?)
}

#[test]
fn keychain_that_keeps_something_else() {
    let dropped = made_in_a_keychain_that_keeps(None);
    let replaced = made_in_a_keychain_that_keeps(Some(known_item()));

    assert!(
        matches!(
            dropped,
            Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
        ),
        "a write that was not kept must end with the error of the keychain, got {dropped:?}"
    );
    assert!(
        matches!(replaced, Err(VaultError::SigningKeyExists)),
        "another key in the item must end with the error that the key exists, got {replaced:?}"
    );
}
