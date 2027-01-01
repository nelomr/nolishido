// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Whole seed is random" (vault): with the random bytes of the system, the keys `first`, made from
//! 32 bytes, and `second`, made with a short seed, have items whose seeds have 32 and 16 bytes, and in
//! neither are the last 8 all zero, as they would be if only a part of the seed was drawn.

use std::sync::Arc;

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

#[test]
fn whole_seed_is_random() {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let [first, second] =
        ["first", "second"].map(|text| key_name(text).expect("the name is valid"));

    let made = [
        vault.make_signing_key(&first),
        vault.make_signing_key_with_short_seed(&second),
    ];

    assert!(
        made.iter().all(Result::is_ok),
        "both keys must be made, got {made:?}"
    );
    for (account, length) in [("signing-key.first", 32), ("signing-key.second", 16)] {
        let text = keychain.text(account).unwrap_or_default();
        let seed = stored_bytes(&text, "seed").unwrap_or_default();
        assert_eq!(
            seed.len(),
            length,
            "{account}: the seed must have {length} bytes"
        );
        // Compared without `assert_ne!` so a failure never prints the seed.
        assert!(
            !seed.ends_with(&[0; 8]),
            "{account}: the last 8 bytes of the seed must not be all zero"
        );
    }
}
