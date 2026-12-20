// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The OS keychain adapter of `KeychainStore`.

use crate::domain::{KeychainError, SecretDocument};
use crate::ports::KeychainStore;

/// The OS keychain (macOS Keychain, Windows Credential Manager) behind the `os-keychain` feature.
#[derive(Debug, Default)]
pub struct OsKeychain;

impl OsKeychain {
    /// An adapter of the OS keychain of this machine.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl KeychainStore for OsKeychain {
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
