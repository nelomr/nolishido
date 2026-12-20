// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The 32-byte master key of one trust domain, zeroized on drop. It never leaves the vault.
pub(crate) struct MasterKey(zeroize::Zeroizing<[u8; 32]>);

impl MasterKey {
    /// Wraps `key` as given.
    #[must_use]
    pub(crate) fn new(key: zeroize::Zeroizing<[u8; 32]>) -> Self {
        Self(key)
    }

    /// The raw key bytes, borrowed for the HKDF adapter and the keychain item writer only.
    #[must_use]
    pub(crate) fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Debug for MasterKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Display for MasterKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[cfg(test)]
mod tests;
