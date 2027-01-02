// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Hidden key when one with a short seed is asked for" (vault): the keychain has the item of the
//! signing key `first`, says at every read that there is none and refuses to add one that is there. The
//! vault refuses to make `first` with a short seed because it exists, and the item stays.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::earlier_keys::earlier_keys;
use crate::keychain_that_never_shows_the_item_it_has::HiddenKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn hidden_key_when_one_with_a_short_seed_is_asked_for() {
    let kept = earlier_keys()
        .expect("the earlier vault makes the key")
        .keychain;
    let before = kept.items();
    let vault = notes_vault(Arc::new(HiddenKeychain { kept: kept.clone() }))
        .expect("the bundle id is valid");

    let made =
        vault.make_signing_key_with_short_seed(&key_name("first").expect("the name is valid"));

    assert!(
        matches!(made, Err(VaultError::SigningKeyExists)),
        "the vault must say that the signing key exists, got {made:?}"
    );
    // Compared without `assert_eq!` so a failure never prints a key.
    assert!(kept.items() == before, "the item must stay as it was");
}
