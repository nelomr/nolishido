// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item as it is written" (vault): the key `first`, made in an empty keychain, leaves one
//! item, under the bundle id and the account `signing-key.first`, whose text is that of the known item
//! letter by letter, but for the two values in base64, each of 32 bytes.

use std::sync::Arc;

use crate::known_item::item_text;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

#[test]
fn item_as_it_is_written() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let made = vault.make_signing_key(&first);

    assert!(made.is_ok(), "the key must be made, got {made:?}");
    let names: Vec<_> = keychain.items().into_keys().collect();
    assert_eq!(
        names,
        [(
            "com.example.notes".to_owned(),
            "signing-key.first".to_owned()
        )],
        "there must be one item, with this service and this account"
    );
    let text = keychain
        .text("signing-key.first")
        .expect("the item is there");
    let seed = stored_bytes(&text, "seed").unwrap_or_default();
    let public = stored_bytes(&text, "public_key").unwrap_or_default();
    assert_eq!(
        (seed.len(), public.len()),
        (32, 32),
        "the seed and the public key must be standard base64 of 32 bytes"
    );
    // Compared without `assert_eq!` so a failure never prints the seed.
    assert!(
        text == item_text("first", &seed, &public),
        "the text of the item must be that of the known item, but for its two values in base64"
    );
}
