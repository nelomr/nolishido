// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Exported short seed prints REDACTED" (vault): `Debug` and `Display` of what the vault gives
//! when it exports the short seed of the bytes 1 to 16 are exactly `[REDACTED]`. The exact equality by
//! itself excludes the seed in any form.

use std::sync::Arc;

use zeroize::Zeroizing;

use crate::known_short_seed_item::known_short_seed_item;
use crate::notes_vault::{BUNDLE_ID, key_name, notes_vault};
use crate::seeded_keychain::SeededKeychain;

#[test]
fn exported_short_seed_prints_redacted() {
    let item = Zeroizing::new(known_short_seed_item().into_bytes());
    let keychain = SeededKeychain::new(BUNDLE_ID, "signing-key.first", item);
    let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let exported = vault.export_short_seed(&first);

    let printed = exported.map(|seed| [format!("{seed:?}"), format!("{seed}")]);
    assert!(
        matches!(&printed, Ok(texts) if texts.iter().all(|text| text == "[REDACTED]")),
        "Debug and Display of an exported short seed must print exactly [REDACTED], got {printed:?}"
    );
}
