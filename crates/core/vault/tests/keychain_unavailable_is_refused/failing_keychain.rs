// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `KeychainStore` fake whose every read and write fails, standing in for an unavailable OS
//! keychain.

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument};

/// A keychain that refuses every read and write with [`KeychainError::Unavailable`].
pub struct FailingKeychain;

impl KeychainStore for FailingKeychain {
    fn read(
        &self,
        _service: &str,
        _account: &str,
    ) -> Result<Option<SecretDocument>, KeychainError> {
        Err(KeychainError::Unavailable)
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
