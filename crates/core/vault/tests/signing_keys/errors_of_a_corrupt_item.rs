// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Errors of a corrupt item" (vault): when the vault refuses to sign with a corrupt item, the
//! `Display` and the `Debug` of the error are exactly those of `VaultError::CorruptKeychainItem`, which
//! by itself excludes the seed in any form.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::corrupt_items::corrupt_items;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn errors_of_a_corrupt_item() {
    let corrupt_item = VaultError::CorruptKeychainItem;
    let first = key_name("first").expect("the name is valid");
    for (change, text) in corrupt_items() {
        let keychain = MemoryKeychain::with_items(&[("signing-key.first", text)]);
        let vault = notes_vault(Arc::new(keychain)).expect("the bundle id is valid");

        let Err(error) = vault.sign(&first, b"bytes") else {
            panic!("{change}: the vault must refuse to sign, but gave a signature");
        };

        assert_eq!(
            error.to_string(),
            corrupt_item.to_string(),
            "{change}: the text of the error must be that of a corrupt item"
        );
        assert_eq!(
            format!("{error:?}"),
            format!("{corrupt_item:?}"),
            "{change}: the debug text of the error must be that of a corrupt item"
        );
    }
}
