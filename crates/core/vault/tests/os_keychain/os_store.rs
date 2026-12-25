// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One item of the OS credential store, which the tests use to delete it and to read its attributes back
//! without the vault.

use std::error::Error;

#[cfg(windows)]
use keyring_core::Entry;
#[cfg(target_os = "macos")]
use security_framework::item::{ItemClass, ItemSearchOptions};
#[cfg(target_os = "macos")]
use security_framework::os::macos::keychain::{SecKeychain, SecPreferencesDomain};

/// The item of a service and an account in the default keychain of the user. It may not exist.
#[cfg(target_os = "macos")]
pub struct OsItem {
    keychain: SecKeychain,
    service: String,
    account: String,
}

#[cfg(target_os = "macos")]
impl OsItem {
    /// The item of `service` and `account`.
    pub fn new(service: &str, account: &str) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            keychain: SecKeychain::default_for_domain(SecPreferencesDomain::User)?,
            service: service.to_owned(),
            account: account.to_owned(),
        })
    }

    /// Deletes the stored item.
    pub fn delete(&self) -> Result<(), Box<dyn Error>> {
        ItemSearchOptions::new()
            .keychains(std::slice::from_ref(&self.keychain))
            .class(ItemClass::generic_password())
            .service(&self.service)
            .account(&self.account)
            .delete()?;
        Ok(())
    }
}

/// Always `None`: a macOS item has no such attribute.
#[cfg(target_os = "macos")]
pub fn persistence(_item: &OsItem) -> Option<String> {
    None
}

/// The entry of a service and an account in the Credential Manager. It may not exist.
#[cfg(windows)]
pub struct OsItem(Entry);

#[cfg(windows)]
impl OsItem {
    /// The entry of `service` and `account`.
    pub fn new(service: &str, account: &str) -> Result<Self, Box<dyn Error>> {
        let store: std::sync::Arc<keyring_core::CredentialStore> =
            windows_native_keyring_store::Store::new()?;
        Ok(Self(Entry::new_in_store(&store, service, account)?))
    }

    /// Deletes the stored credential.
    pub fn delete(&self) -> Result<(), Box<dyn Error>> {
        self.0.delete_credential()?;
        Ok(())
    }
}

/// The persistence of the stored credential, `None` when there is none or it does not say it.
#[cfg(windows)]
pub fn persistence(item: &OsItem) -> Option<String> {
    item.0.get_attributes().ok()?.remove("persistence")
}
