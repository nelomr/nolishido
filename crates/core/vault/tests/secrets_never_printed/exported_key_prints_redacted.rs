// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Exported key prints REDACTED" (vault): `Debug` and `Display` of what the vault gives when
//! it exports the key of TEST 1 of RFC 8032, section 7.1, are exactly `[REDACTED]`. The exact equality
//! by itself excludes the key in any form.

use std::sync::Arc;

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};
use zeroize::Zeroizing;

use crate::known_item::known_item;
use crate::notes_vault::{BUNDLE_ID, key_name, notes_vault};

/// In-memory `KeychainStore` fake whose only item is that of the known signing key `first`, standing in
/// for the OS keychain. It refuses every write.
struct KnownItemKeychain;

impl KeychainStore for KnownItemKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let holds_item = service == BUNDLE_ID && account == "signing-key.first";
        Ok(holds_item.then(|| SecretDocument::new(Zeroizing::new(known_item().into_bytes()))))
    }

    fn write(
        &self,
        _service: &str,
        _account: &str,
        _document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        Err(KeychainError::Unavailable)
    }
}

#[test]
fn exported_key_prints_redacted() {
    let vault = notes_vault(Arc::new(KnownItemKeychain)).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let exported = vault.export_signing_key(&first);

    let printed = exported.map(|seed| [format!("{seed:?}"), format!("{seed}")]);
    assert!(
        matches!(&printed, Ok(texts) if texts.iter().all(|text| text == "[REDACTED]")),
        "Debug and Display of an exported key must print exactly [REDACTED], got {printed:?}"
    );
}
