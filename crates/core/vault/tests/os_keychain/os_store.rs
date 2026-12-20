// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The OS credential store the tests use to delete items and read their attributes back, as the
//! keychain spike did (`Store::new()` of each store crate).

use std::sync::Arc;

use keyring_core::CredentialStore;

/// The macOS keychain store.
#[cfg(target_os = "macos")]
pub fn os_store() -> keyring_core::Result<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = apple_native_keyring_store::keychain::Store::new()?;
    Ok(store)
}

/// The Windows Credential Manager store.
#[cfg(windows)]
pub fn os_store() -> keyring_core::Result<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new()?;
    Ok(store)
}
