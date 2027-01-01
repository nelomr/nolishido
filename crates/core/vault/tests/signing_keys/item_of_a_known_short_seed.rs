// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item of a known short seed" (vault): with the item whose short seed is the bytes 1 to 16 in
//! the account `signing-key.first`, the vault gives the public key that begins with `01fa53fa` and ends
//! with `0ce37a63`, and signs `test message` with the signature that begins with `cb199e1b` and ends with
//! `3749750e`. Both were calculated with another implementation.

use std::sync::Arc;

use crate::known_short_seed_item::known_short_seed_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// The public key of the item.
const PUBLIC: [u8; 32] = [
    0x01, 0xfa, 0x53, 0xfa, 0x5a, 0x7e, 0x77, 0x79, 0x8f, 0x88, 0x2e, 0xce, 0x20, 0xb1, 0xab, 0xc0,
    0x0b, 0xb3, 0x58, 0xa9, 0xe5, 0x5a, 0x20, 0x2d, 0x0d, 0x06, 0x76, 0xbd, 0x0c, 0xe3, 0x7a, 0x63,
];

/// The signature of `test message` with the key of the item.
const SIGNATURE: [u8; 64] = [
    0xcb, 0x19, 0x9e, 0x1b, 0xfd, 0x4e, 0x3d, 0xaa, 0x10, 0x5e, 0x48, 0x32, 0xee, 0xdf, 0xa3, 0x64,
    0x13, 0xe1, 0xf4, 0x42, 0x05, 0xe4, 0xef, 0xb9, 0xe2, 0x7e, 0x82, 0x60, 0x44, 0xc2, 0x1e, 0x3e,
    0x2e, 0x84, 0x8b, 0xbc, 0x81, 0x95, 0xe8, 0x95, 0x9b, 0xad, 0xf8, 0x87, 0x59, 0x9b, 0x73, 0x10,
    0xad, 0x1b, 0x70, 0x47, 0xef, 0x11, 0xb6, 0x82, 0xe0, 0xd0, 0x68, 0xf7, 0x37, 0x49, 0x75, 0x0e,
];

#[test]
fn item_of_a_known_short_seed() {
    let keychain = MemoryKeychain::with_items(&[("signing-key.first", known_short_seed_item())]);
    let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let asked = vault.signing_public_key(&first);
    let signed = vault.sign(&first, b"test message");

    assert!(
        matches!(asked, Ok(Some(public)) if public == PUBLIC),
        "the vault must give the public key of the known short seed, {PUBLIC:02x?}, got {asked:02x?}"
    );
    assert!(
        matches!(signed, Ok(signature) if signature == SIGNATURE),
        "the vault must give the signature of the known short seed, {SIGNATURE:02x?}, got {signed:02x?}"
    );
}
