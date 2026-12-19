// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The 32-byte key of one store file, zeroized on drop.
pub struct FileKey(zeroize::Zeroizing<[u8; 32]>);

impl FileKey {
    /// Wraps `key` as given.
    #[must_use]
    pub fn new(key: zeroize::Zeroizing<[u8; 32]>) -> Self {
        Self(key)
    }

    /// The raw key bytes. Temporary: it is narrowed when the file key derivation lands.
    #[must_use]
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Debug for FileKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Display for FileKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}
