// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The lowercase hex digit of each nibble value.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The 32-byte key of one store file, zeroized on drop.
pub struct FileKey(zeroize::Zeroizing<[u8; 32]>);

impl FileKey {
    /// Wraps `key` as given.
    #[must_use]
    pub(crate) fn new(key: zeroize::Zeroizing<[u8; 32]>) -> Self {
        Self(key)
    }

    /// The key as 64 lowercase hex digits, for the store's `PRAGMA key`; the text is zeroized on drop.
    ///
    /// The digits are written straight into the zeroized text, whose capacity is reserved up front so
    /// no unzeroized copy is ever left behind by a reallocation.
    #[must_use]
    pub fn expose_hex(&self) -> zeroize::Zeroizing<String> {
        let mut hex = zeroize::Zeroizing::new(String::with_capacity(self.0.len() * 2));
        for byte in self.0.iter() {
            hex.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
            hex.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
        }
        hex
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

#[cfg(test)]
mod tests;
