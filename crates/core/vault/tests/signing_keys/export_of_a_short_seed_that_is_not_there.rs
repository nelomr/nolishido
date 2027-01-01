// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Export of a short seed that is not there" (vault): with the item of a known key, made from 32
//! bytes, under `first` only, the vault refuses to export the short seed of `first` with the error that it
//! was not made with one, and that of `second` with the error that the key is missing.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn export_of_a_short_seed_that_is_not_there() {
    let keychain = MemoryKeychain::with_items(&[("signing-key.first", known_item())]);
    let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");
    let names = ["first", "second"].map(|text| key_name(text).expect("the name is valid"));

    let [of_first, of_second] = names.each_ref().map(|name| vault.export_short_seed(name));

    assert!(
        matches!(of_first, Err(VaultError::NoShortSeed)),
        "the vault must say that `first` was not made with a short seed, got {of_first:?}"
    );
    assert!(
        matches!(of_second, Err(VaultError::MissingSigningKey)),
        "the vault must say that `second` is missing, got {of_second:?}"
    );
}
