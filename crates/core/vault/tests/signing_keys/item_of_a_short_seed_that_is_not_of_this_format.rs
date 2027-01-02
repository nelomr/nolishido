// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item of a short seed that is not of this format" (vault): the item of a known short seed
//! changed in one thing each time is refused with the corrupt-item error when the vault is asked to sign,
//! to make the key with a short seed and to export its short seed, and it stays as it was.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::VaultError;

use crate::known_short_seed_exported::KEY;
use crate::known_short_seed_item::known_short_seed_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

/// Each corrupt item of the signing key `first`, named by what was changed.
fn corrupt_short_seed_items() -> [(&'static str, String); 4] {
    let item = known_short_seed_item();
    [
        (
            "`algorithm` is `ed25519`",
            item.replace("ed25519-from-sha512-half", "ed25519"),
        ),
        (
            "`seed` is the 32 bytes of its key",
            item.replace("AQIDBAUGBwgJCgsMDQ4PEA==", &STANDARD.encode(KEY)),
        ),
        (
            // The first byte is 0x81 in place of 0x01.
            "the first bit of the seed is another",
            item.replace(r#""AQID"#, r#""gQID"#),
        ),
        (
            // That public key was calculated with another implementation.
            "`seed` has 15 bytes, and the public key is that of those 15 and a zero",
            item.replace("AQIDBAUGBwgJCgsMDQ4PEA==", "AQIDBAUGBwgJCgsMDQ4P")
                .replace(
                    "AfpT+lp+d3mPiC7OILGrwAuzWKnlWiAtDQZ2vQzjemM=",
                    "mc54rFAMoesKTkBNsmuvHto14WEA+Dczj2TdxPRFKDg=",
                ),
        ),
    ]
}

#[test]
fn item_of_a_short_seed_that_is_not_of_this_format() {
    let first = key_name("first").expect("the name is valid");
    for (change, text) in corrupt_short_seed_items() {
        let keychain = Arc::new(MemoryKeychain::with_items(&[("signing-key.first", text)]));
        let before = keychain.items();
        let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");

        let requests = [
            ("signing", vault.sign(&first, b"bytes").map(drop)),
            (
                "making the key with a short seed",
                vault.make_signing_key_with_short_seed(&first).map(drop),
            ),
            (
                "exporting the short seed",
                vault.export_short_seed(&first).map(drop),
            ),
        ];

        for (request, answer) in requests {
            assert!(
                matches!(answer, Err(VaultError::CorruptKeychainItem)),
                "{change}: {request} must be refused as a corrupt item, got {answer:?}"
            );
        }
        assert_eq!(
            keychain.items(),
            before,
            "{change}: the item must stay as it was"
        );
    }
}
