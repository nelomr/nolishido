// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Key that the vault made is exported" (vault): the keys `first` and `second`, made by the
//! vault, are exported, and the Ed25519 key that `aws-lc-rs` makes from the bytes of each, with no help
//! of the vault, has the public key that the vault gave when it made that name.

use std::sync::Arc;

use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _};

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn key_that_the_vault_made_is_exported() {
    let vault =
        notes_vault(Arc::new(MemoryKeychain::with_items(&[]))).expect("the bundle id is valid");
    let names = ["first", "second"].map(|text| key_name(text).expect("the name is valid"));
    let made = names
        .each_ref()
        .map(|name| vault.make_signing_key(name).expect("the key is made"));

    let exported = names.each_ref().map(|name| vault.export_signing_key(name));

    assert!(
        exported.iter().all(Result::is_ok),
        "both keys must be exported, got {exported:?}"
    );
    let public_keys = exported.map(|seed| {
        let seed = seed.expect("the key was exported");
        let pair =
            Ed25519KeyPair::from_seed_unchecked(seed.expose_bytes()).expect("32 bytes make a key");
        pair.public_key().as_ref().to_vec()
    });
    assert_eq!(
        public_keys,
        made.map(|public| public.to_vec()),
        "the bytes of each name must make the public key that the vault gave for it"
    );
}
