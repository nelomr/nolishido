// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The vault of the app `com.example.notes` over a keychain, and the names of its signing keys.

use std::sync::Arc;

use nolishido_vault::{BundleId, KeychainStore, SigningKeyName, Vault, VaultError};

/// The bundle id of the vault, and so the service of its keychain items.
pub const BUNDLE_ID: &str = "com.example.notes";

/// A vault of [`BUNDLE_ID`] over `keychain`.
pub fn notes_vault(keychain: Arc<dyn KeychainStore>) -> Result<Vault, VaultError> {
    Ok(Vault::new(BundleId::new(BUNDLE_ID.to_owned())?, keychain))
}

/// The name `text` of a signing key.
pub fn key_name(text: &str) -> Result<SigningKeyName, VaultError> {
    SigningKeyName::new(text.to_owned())
}
