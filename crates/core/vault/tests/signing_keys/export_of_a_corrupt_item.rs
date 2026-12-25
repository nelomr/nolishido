// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Export of a corrupt item" (vault): the vault refuses to export the item of a known key
//! changed in one thing each time, and that item under another name. The `Display` and the `Debug` of
//! the error are exactly those of `VaultError::CorruptKeychainItem`, and the item stays as it was.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use nolishido_vault::VaultError;

use crate::corrupt_items::corrupt_items;
use crate::known_item::known_item;
use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn export_of_a_corrupt_item() {
    let corrupt_item = VaultError::CorruptKeychainItem;
    let copied = ("the item is that of `first`", known_item());
    let changed = corrupt_items().into_iter().map(|item| ("first", item));
    for (name, (change, text)) in changed.chain([("second", copied)]) {
        let account = format!("signing-key.{name}");
        let keychain = Arc::new(MemoryKeychain::with_items(&[(&account, text)]));
        let before = keychain.items();
        let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
        let name = key_name(name).expect("the name is valid");

        let Err(error) = vault.export_signing_key(&name) else {
            panic!("{change}: the vault must refuse to export, but gave a key");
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
        assert_eq!(
            keychain.items(),
            before,
            "{change}: the item must stay as it was"
        );
        assert_eq!(
            keychain.writes.load(Ordering::SeqCst),
            0,
            "{change}: nothing must be written"
        );
    }
}
