// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Export of a name with no key" (vault): with a key under `first` only, the vault refuses to
//! export `second` with the error that the key is missing, and writes nothing.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use nolishido_vault::VaultError;

use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn export_of_a_name_with_no_key() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "signing-key.first",
        known_item(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let second = key_name("second").expect("the name is valid");

    let exported = vault.export_signing_key(&second);

    assert!(
        matches!(exported, Err(VaultError::MissingSigningKey)),
        "the vault must refuse to export a missing key, got {exported:?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
