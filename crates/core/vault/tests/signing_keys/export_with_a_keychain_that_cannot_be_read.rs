// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Export with a keychain that cannot be read" (vault): when the reads of the keychain fail,
//! the export of `first` ends with the error of the keychain, and not with that of a missing key.

use std::sync::Arc;

use nolishido_vault::{KeychainError, VaultError};

use crate::failing_keychain::FailingKeychain;
use crate::notes_vault::{key_name, notes_vault};

#[test]
fn export_with_a_keychain_that_cannot_be_read() {
    let vault = notes_vault(Arc::new(FailingKeychain)).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let exported = vault.export_signing_key(&first);

    assert!(
        matches!(
            exported,
            Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
        ),
        "the export must end with the error of the keychain, got {exported:?}"
    );
}
