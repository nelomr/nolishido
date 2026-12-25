// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Trust domain and signing key with the same text" (vault): in a keychain with the master
//! key of the trust domain `first`, making the signing key `first` adds a second item and leaves that
//! of the master key unchanged.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn trust_domain_and_signing_key_with_the_same_text() {
    let master_key_item = format!(
        r#"{{"v":1,"master_key":"{}","files":{{}}}}"#,
        STANDARD.encode([0x5a; 32])
    );
    let keychain = Arc::new(MemoryKeychain::with_items(&[(
        "master-key.first",
        master_key_item.clone(),
    )]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let made = vault.make_signing_key(&first);

    assert!(made.is_ok(), "the key must be made, got {made:?}");
    let accounts: Vec<_> = keychain
        .items()
        .into_keys()
        .map(|(_, account)| account)
        .collect();
    assert_eq!(
        accounts,
        ["master-key.first", "signing-key.first"],
        "the keychain must have the item of each key"
    );
    assert_eq!(
        keychain.text("master-key.first"),
        Some(master_key_item),
        "the item of the master key must be unchanged"
    );
}
