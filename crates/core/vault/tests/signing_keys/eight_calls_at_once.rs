// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Eight calls at once" (vault): eight threads ask one vault at once to make the key
//! `first`, four of them with a short seed. One gets a public key and seven the error that the key exists,
//! and the keychain was written once, with that public key.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Barrier};
use std::thread;

use nolishido_vault::VaultError;

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

const CALLS: usize = 8;

#[test]
fn eight_calls_at_once() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");
    let start = Barrier::new(CALLS);
    let call = |with_short_seed: bool| {
        start.wait();
        if with_short_seed {
            vault.make_signing_key_with_short_seed(&first)
        } else {
            vault.make_signing_key(&first)
        }
    };

    let answers: Vec<_> = thread::scope(|scope| {
        let calls: Vec<_> = (0..CALLS)
            .map(|index| scope.spawn(move || call(index % 2 == 0)))
            .collect();
        calls
            .into_iter()
            .map(|call| call.join().expect("the call ends"))
            .collect()
    });

    let given: Vec<_> = answers.iter().flatten().collect();
    assert_eq!(given.len(), 1, "one call must get a key, got {answers:?}");
    let refused = answers
        .iter()
        .filter(|answer| matches!(answer, Err(VaultError::SigningKeyExists)))
        .count();
    assert_eq!(
        refused,
        CALLS - 1,
        "the others must get the error that the key exists, got {answers:?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        1,
        "the keychain must be written once"
    );
    let item = keychain.text("signing-key.first").unwrap_or_default();
    assert_eq!(
        stored_bytes(&item, "public_key"),
        Some(given[0].to_vec()),
        "the item must have the public key that was given"
    );
}
