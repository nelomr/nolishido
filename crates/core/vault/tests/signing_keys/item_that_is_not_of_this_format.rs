// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item that is not of this format" (vault): the item of a known key changed in one thing
//! each time is refused with the corrupt-item error when the vault is asked for its public key, to sign
//! and to make the key, and it stays as it was.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use nolishido_vault::VaultError;

use crate::corrupt_items::corrupt_items;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn item_that_is_not_of_this_format() {
    let first = key_name("first").expect("the name is valid");
    for (change, text) in corrupt_items() {
        let keychain = Arc::new(MemoryKeychain::with_items(&[("signing-key.first", text)]));
        let before = keychain.items();
        let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");

        let requests = [
            (
                "asking for the public key",
                vault.signing_public_key(&first).map(drop),
            ),
            ("signing", vault.sign(&first, b"bytes").map(drop)),
            ("making the key", vault.make_signing_key(&first).map(drop)),
        ];

        for (request, answer) in requests {
            assert!(
                matches!(answer, Err(VaultError::CorruptKeychainItem)),
                "{change}: {request} must be refused as a corrupt item, got {answer:?}"
            );
        }
        assert_eq!(
            keychain.items(),
            before,
            "{change}: the item must stay as it was"
        );
        assert_eq!(
            keychain.writes.load(Ordering::SeqCst),
            0,
            "{change}: nothing must be written"
        );
    }
}
