// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The OS keychain adapter of `KeychainStore`: the type, whose port each system implements in its file.

#[cfg(windows)]
mod credential_manager;
#[cfg(target_os = "macos")]
mod login_keychain;
#[cfg(target_os = "macos")]
mod login_keychain_rules;

/// The OS keychain (macOS Keychain, Windows Credential Manager) behind the `os-keychain` feature.
///
/// It opens the keychain on each call, so it holds no state and `new()` cannot fail. On macOS it is the
/// default keychain of the user, and it is opened before it is looked into: a keychain that does not open
/// is [`KeychainError::Unavailable`](crate::KeychainError::Unavailable).
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct OsKeychain;

impl OsKeychain {
    /// An adapter of the OS keychain of this machine.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}
