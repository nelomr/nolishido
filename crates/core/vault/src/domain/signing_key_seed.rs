// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The 32 bytes from which RFC 8032 makes a signing key. Who has them has the key. Wiped on drop.
// The bytes stay in one place of the heap, since a move of them would leave a copy that nobody wipes.
pub struct SigningKeySeed(Box<zeroize::Zeroizing<[u8; 32]>>);

impl SigningKeySeed {
    /// Wraps `seed` as given.
    #[must_use]
    pub(crate) fn new(seed: Box<zeroize::Zeroizing<[u8; 32]>>) -> Self {
        Self(seed)
    }

    /// The bytes. A copy of them is not wiped by this type.
    #[must_use]
    pub fn expose_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Debug for SigningKeySeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Display for SigningKeySeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}
