// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Name with no key" (vault): with a key under `first` only, the vault says that there is no
//! public key of `second`, refuses to sign with it with the error that the key is missing, and writes
//! nothing.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use nolishido_vault::VaultError;

use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn name_with_no_key() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let second = key_name("second").expect("the name is valid");

    let asked = vault.signing_public_key(&second);
    let signed = vault.sign(&second, b"bytes");

    assert!(
        matches!(asked, Ok(None)),
        "the vault must say that there is no key, got {asked:?}"
    );
    assert!(
        matches!(signed, Err(VaultError::MissingSigningKey)),
        "the vault must refuse to sign with a missing key, got {signed:?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
