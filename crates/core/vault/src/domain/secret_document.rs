// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The secret of one keychain item as a zeroized byte buffer. Its accessor stays public because the
/// document crosses the unsealed `KeychainStore` port, so an implementation outside this crate must
/// read its bytes.
pub struct SecretDocument(zeroize::Zeroizing<Vec<u8>>);

impl SecretDocument {
    /// Wraps `bytes` as given.
    #[must_use]
    pub fn new(bytes: zeroize::Zeroizing<Vec<u8>>) -> Self {
        Self(bytes)
    }

    /// The document bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Debug for SecretDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Display for SecretDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}
