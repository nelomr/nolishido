// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Name that has a key of the other kind" (vault): with the item of a known key under `first` and
//! a key `second` that the vault made with a short seed, the vault refuses to make `first` with a short
//! seed and `second` from 32 bytes, because each exists, and both items stay as they were.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn name_that_has_a_key_of_the_other_kind() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let [first, second] =
        ["first", "second"].map(|text| key_name(text).expect("the name is valid"));
    let made = vault.make_signing_key_with_short_seed(&second);
    assert!(
        made.is_ok(),
        "the key `second` must be made with a short seed, got {made:?}"
    );
    let before = keychain.items();

    let requests = [
        (
            "making `first` with a short seed",
            vault.make_signing_key_with_short_seed(&first),
        ),
        (
            "making `second` from 32 bytes",
            vault.make_signing_key(&second),
        ),
    ];

    for (request, answer) in requests {
        assert!(
            matches!(answer, Err(VaultError::SigningKeyExists)),
            "{request} must be refused because the key exists, got {answer:?}"
        );
    }
    // Compared without `assert_eq!` so a failure never prints the seed that was made.
    assert!(
        keychain.items() == before,
        "both items must stay as they were"
    );
}
