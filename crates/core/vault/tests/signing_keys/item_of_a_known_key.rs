// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item of a known key" (vault): with the key of TEST 1 of RFC 8032, section 7.1, in the
//! account `signing-key.first`, the vault gives the public key of that test, which begins with
//! `d75a9801` and ends with `f707511a`.

use std::sync::Arc;

use crate::known_item::{PUBLIC, known_item};
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn item_of_a_known_key() {
    let keychain = MemoryKeychain::with_items(&[("signing-key.first", known_item())]);
    let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let answer = vault.signing_public_key(&first);

    assert!(
        matches!(answer, Ok(Some(public)) if public == PUBLIC),
        "the vault must give the public key of TEST 1, {PUBLIC:02x?}, got {answer:02x?}"
    );
}
