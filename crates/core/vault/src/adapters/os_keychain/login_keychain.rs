// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `KeychainStore` over the default keychain of the user on macOS, which is the login keychain, through
//! `security-framework`.

use security_framework::os::macos::keychain::{SecKeychain, SecPreferencesDomain};
use security_framework::os::macos::keychain_item::SecKeychainItem;
use security_framework::os::macos::passwords::SecKeychainItemPassword;
use zeroize::Zeroizing;

use super::OsKeychain;
use super::login_keychain_rules::{check_names, failed_add, failed_find};
use crate::domain::{KeychainError, SecretDocument};
use crate::ports::KeychainStore;

impl KeychainStore for OsKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let keychain = open_keychain(service, account)?;
        let found = find(&keychain, service, account)?;
        Ok(found.map(|(secret, _)| SecretDocument::new(Zeroizing::new(secret.to_vec()))))
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        let keychain = open_keychain(service, account)?;
        match find(&keychain, service, account)? {
            Some((_, mut item)) => item.set_password(document.bytes()),
            None => keychain.add_generic_password(service, account, document.bytes()),
        }
        .map_err(|_| KeychainError::Unavailable)
    }

    fn add(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        open_keychain(service, account)?
            .add_generic_password(service, account, document.bytes())
            .map_err(|error| failed_add(error.code()))
    }
}

/// The default keychain of the user, open, to look for the item of `service` and `account`.
///
/// macOS says that an item is not there also when it could not open the file of the keychain. To unlock
/// it first gives the real error, when macOS does not hold the keychain open already. It asks nothing when
/// the keychain is unlocked already.
///
/// macOS holds a keychain open for some seconds after each use. Then the unlock answers "ok" even if the
/// file cannot be opened, and the find could still answer that there is no item, in a rare case that
/// nobody has seen. The same can happen for an instant while another process writes over the item.
/// Nothing is replaced then, since macOS refuses to add an item that is there.
fn open_keychain(service: &str, account: &str) -> Result<SecKeychain, KeychainError> {
    check_names(service, account)?;
    let mut keychain = SecKeychain::default_for_domain(SecPreferencesDomain::User)
        .map_err(|_| KeychainError::Unavailable)?;
    keychain
        .unlock(None)
        .map_err(|_| KeychainError::Unavailable)?;
    Ok(keychain)
}

/// The item of `service` and `account` in `keychain` with its secret, in a buffer of the system, `None`
/// when there is no item.
fn find(
    keychain: &SecKeychain,
    service: &str,
    account: &str,
) -> Result<Option<(SecKeychainItemPassword, SecKeychainItem)>, KeychainError> {
    match keychain.find_generic_password(service, account) {
        Ok(found) => Ok(Some(found)),
        Err(error) => failed_find(error.code()),
    }
}
