// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `KeychainStore` fake holding one item seeded by the test, standing in for the OS keychain. It
//! refuses every write, so a file key the vault returns can only come from the seeded item.

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};
use zeroize::Zeroizing;

/// One keychain item, named by its service and account, and its secret.
pub struct SeededKeychain {
    service: String,
    account: String,
    secret: Zeroizing<Vec<u8>>,
}

impl SeededKeychain {
    /// A keychain whose only item holds `secret` under `service` and `account`.
    pub fn new(service: &str, account: &str, secret: Zeroizing<Vec<u8>>) -> Self {
        Self {
            service: service.to_owned(),
            account: account.to_owned(),
            secret,
        }
    }
}

impl KeychainStore for SeededKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let seeded = service == self.service && account == self.account;
        Ok(seeded.then(|| SecretDocument::new(self.secret.clone())))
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
