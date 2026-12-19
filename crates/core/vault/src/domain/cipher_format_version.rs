// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The `SQLCipher` file format of one store file, as the vault records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CipherFormatVersion(u16);

impl CipherFormatVersion {
    /// Wraps `version` as given, with no check.
    #[must_use]
    pub fn new(version: u16) -> Self {
        Self(version)
    }

    /// The version number.
    #[must_use]
    pub fn get(&self) -> u16 {
        self.0
    }
}
