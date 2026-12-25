// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item copied to another name" (vault): when the account `signing-key.second` has the item
//! of a known key, whose name is `first`, the vault refuses to sign with `second` as a corrupt item.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn item_copied_to_another_name() {
    let keychain = MemoryKeychain::with_items(&[("signing-key.second", known_item())]);
    let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");
    let second = key_name("second").expect("the name is valid");

    let signed = vault.sign(&second, b"bytes");

    assert!(
        matches!(signed, Err(VaultError::CorruptKeychainItem)),
        "the item of `first` must be refused as corrupt under `second`, got {signed:?}"
    );
}
