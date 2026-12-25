// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Known key exported" (vault): with the key of TEST 1 of
//! [RFC 8032, section 7.1](https://www.rfc-editor.org/rfc/rfc8032#section-7.1) under `first`, the vault
//! exports the secret key of that test, which begins with `9d61b19d` and ends with `1cae7f60`, then
//! signs its empty message with the signature of the RFC, and writes nothing.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::known_item::{SEED, known_item};
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// The signature of TEST 1, whose message has no bytes.
const SIGNATURE: [u8; 64] = [
    0xe5, 0x56, 0x43, 0x00, 0xc3, 0x60, 0xac, 0x72, 0x90, 0x86, 0xe2, 0xcc, 0x80, 0x6e, 0x82, 0x8a,
    0x84, 0x87, 0x7f, 0x1e, 0xb8, 0xe5, 0xd9, 0x74, 0xd8, 0x73, 0xe0, 0x65, 0x22, 0x49, 0x01, 0x55,
    0x5f, 0xb8, 0x82, 0x15, 0x90, 0xa3, 0x3b, 0xac, 0xc6, 0x1e, 0x39, 0x70, 0x1c, 0xf9, 0xb4, 0x6b,
    0xd2, 0x5b, 0xf5, 0xf0, 0x59, 0x5b, 0xbe, 0x24, 0x65, 0x51, 0x41, 0x43, 0x8e, 0x7a, 0x10, 0x0b,
];

#[test]
fn known_key_exported() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let exported = vault.export_signing_key(&first);
    let signed = vault.sign(&first, b"");

    let given = exported.map(|seed| *seed.expose_bytes());
    assert!(
        matches!(given, Ok(bytes) if bytes == SEED),
        "the vault must give the secret key of TEST 1, {SEED:02x?}, got {given:02x?}"
    );
    assert!(
        matches!(signed, Ok(signature) if signature == SIGNATURE),
        "the vault must then give the signature of TEST 1, {SIGNATURE:02x?}, got {signed:02x?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
