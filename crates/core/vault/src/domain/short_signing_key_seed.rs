// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The 16 random bytes that a signing key was made from. Who has them has the key. Wiped on drop.
// The bytes stay in one place of the heap, since a move of them would leave a copy that nobody wipes.
pub struct ShortSigningKeySeed(Box<zeroize::Zeroizing<[u8; 16]>>);

impl ShortSigningKeySeed {
    /// Wraps `seed` as given.
    #[must_use]
    pub(crate) fn new(seed: Box<zeroize::Zeroizing<[u8; 16]>>) -> Self {
        Self(seed)
    }

    /// The bytes. A copy of them is not wiped by this type.
    #[must_use]
    pub fn expose_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Debug for ShortSigningKeySeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Writes the fixed text `[REDACTED]` in place of the secret: the bytes never print.
impl std::fmt::Display for ShortSigningKeySeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[REDACTED]")
    }
}
