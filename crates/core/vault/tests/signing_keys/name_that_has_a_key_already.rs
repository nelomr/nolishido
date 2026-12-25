// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Name that has a key already" (vault): with the item of a known key under `first`, as after
//! a program that ended before it had the public key, the vault refuses to make `first`, writes
//! nothing, and then gives the public key of that item.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use nolishido_vault::VaultError;

use crate::known_item::{PUBLIC, known_item};
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn name_that_has_a_key_already() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let made = vault.make_signing_key(&first);
    let asked = vault.signing_public_key(&first);

    assert!(
        matches!(made, Err(VaultError::SigningKeyExists)),
        "the vault must say that the key exists, got {made:?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
    assert!(
        matches!(asked, Ok(Some(public)) if public == PUBLIC),
        "the vault must give the public key of TEST 1, {PUBLIC:02x?}, got {asked:02x?}"
    );
}
