// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Key made and read back" (vault): the keys `first` and `second`, made in an empty
//! keychain, have two public keys that differ and two items, each with the public key that was given;
//! another vault on the same keychain gives the same public key for each name.

use std::sync::Arc;

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

#[test]
fn key_made_and_read_back() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let other_vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let names = ["first", "second"].map(|text| key_name(text).expect("the name is valid"));

    let made = names.each_ref().map(|name| vault.make_signing_key(name));

    assert!(
        made.iter().all(Result::is_ok),
        "both keys must be made, got {made:02x?}"
    );
    let given = made.map(Result::ok);
    assert_ne!(given[0], given[1], "the two public keys must differ");
    assert_eq!(
        keychain.items().len(),
        2,
        "the keychain must have two items"
    );
    let kept = ["signing-key.first", "signing-key.second"].map(|account| {
        let text = keychain.text(account).unwrap_or_default();
        stored_bytes(&text, "public_key")
    });
    assert_eq!(
        kept,
        given.map(|public| public.map(Vec::from)),
        "each item must have the public key that was given"
    );
    let asked = names
        .each_ref()
        .map(|name| other_vault.signing_public_key(name).ok().flatten());
    assert_eq!(
        asked, given,
        "another vault must give the same public key for each name"
    );
}
