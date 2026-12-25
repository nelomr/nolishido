// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Log at its most detailed level" (vault): with every log line kept, at every level, a key is
//! made, its public key asked for, 11 bytes signed and the key exported, and then each corrupt item is
//! read. No line has a seed, the bytes or the signature in any form; one says that the key `first` was
//! made and another that it was exported, so the lines of the vault are among those kept.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::capturing_logger::{install, lines};
use crate::corrupt_items::{corrupt_items, seed_with_another_first_bit};
use crate::known_item::SEED;
use crate::memory_keychain::MemoryKeychain;
use crate::needles::labels_of_the_needles_in;
use crate::notes_vault::{key_name, notes_vault};
use crate::used_key::use_a_new_key;

#[test]
fn log_at_its_most_detailed_level() {
    install().expect("the capturing logger is installed once");

    let used = use_a_new_key();
    let read = corrupt_items().into_iter().map(read_corrupt_item);
    let not_refused: Vec<_> = read.flatten().collect();

    assert!(
        used.is_ok(),
        "the key must be made, given, used and exported, got {:?}",
        used.err()
    );
    assert!(
        not_refused.is_empty(),
        "each corrupt item must be read and refused, but not {not_refused:?}"
    );
    let lines = lines();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("signing key made") && line.contains("first")),
        "a line must say that the key `first` was made, got {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("signing key exported: first")),
        "a line must say that the key `first` was exported, got {lines:?}"
    );
    let mut secrets = used.expect("the key was used");
    secrets.extend([
        ("the seed of the corrupt items", SEED.to_vec()),
        ("the seed of 31 bytes", SEED[..31].to_vec()),
        (
            "the seed with another first bit",
            seed_with_another_first_bit().to_vec(),
        ),
    ]);
    let labels = labels_of_the_needles_in(&lines, &secrets);
    assert!(
        labels.is_empty(),
        "no line may have a secret, found {labels:?}"
    );
}

/// Asks for the public key of `first` with the item `text` in the keychain. Gives `change`, the name of
/// the item, when the vault does not refuse it as corrupt.
fn read_corrupt_item((change, text): (&'static str, String)) -> Option<&'static str> {
    let keychain = MemoryKeychain::with_items(&[("signing-key.first", text)]);
    let answer = notes_vault(Arc::new(keychain))
        .and_then(|vault| vault.signing_public_key(&key_name("first")?));
    (!matches!(answer, Err(VaultError::CorruptKeychainItem))).then_some(change)
}
