// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Known short seed exported" (vault): with the item whose short seed is the bytes 1 to 16 under
//! `first`, the vault exports those 16 bytes, then the 32 bytes of the signing key, which begin with
//! `b4c4e046` and end with `7f15c4f3`, and writes nothing.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::known_short_seed_item::known_short_seed_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// The short seed of the item.
const SHORT_SEED: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

/// The 32 bytes of the key of the item: the first half of the SHA-512 (FIPS 180-4) of [`SHORT_SEED`],
/// calculated with another implementation.
pub const KEY: [u8; 32] = [
    0xb4, 0xc4, 0xe0, 0x46, 0x82, 0x6b, 0xd2, 0x61, 0x90, 0xd0, 0x97, 0x15, 0xfc, 0x31, 0xf4, 0xe6,
    0xa7, 0x28, 0x20, 0x4e, 0xad, 0xd1, 0x12, 0x90, 0x5b, 0x08, 0xb1, 0x4b, 0x7f, 0x15, 0xc4, 0xf3,
];

#[test]
fn known_short_seed_exported() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_short_seed_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let short_seed = vault.export_short_seed(&first);
    let signing_key = vault.export_signing_key(&first);

    let given = short_seed.map(|seed| *seed.expose_bytes());
    assert!(
        matches!(given, Ok(bytes) if bytes == SHORT_SEED),
        "the vault must give the short seed of the item, {SHORT_SEED:02x?}, got {given:02x?}"
    );
    let given = signing_key.map(|seed| *seed.expose_bytes());
    assert!(
        matches!(given, Ok(bytes) if bytes == KEY),
        "the vault must then give the 32 bytes of the key, {KEY:02x?}, got {given:02x?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
