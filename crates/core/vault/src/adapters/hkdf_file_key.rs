// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! File key derivation with HKDF-SHA256 through `aws-lc-rs`.

use aws_lc_rs::hkdf::{HKDF_SHA256, KeyType, Salt};

use crate::domain::{FileKey, MasterKey, VaultError};

#[cfg(test)]
mod tests;

/// The key of one store file: HKDF-SHA256 of `master_key` with an empty salt and `info`.
///
/// # Errors
///
/// [`VaultError::KeyDerivationFailed`] when the key cannot be derived.
pub(crate) fn hkdf_file_key(master_key: &MasterKey, info: &[u8]) -> Result<FileKey, VaultError> {
    let mut key = zeroize::Zeroizing::new([0_u8; 32]);
    hkdf_sha256(&[], master_key.bytes(), info, key.as_mut_slice())?;
    Ok(FileKey::new(key))
}

/// The HKDF output length `aws-lc-rs` expands to: the length of the caller's buffer.
struct OutputLen(usize);

impl KeyType for OutputLen {
    fn len(&self) -> usize {
        self.0
    }
}

/// Fills `out` with the HKDF-SHA256 output (RFC 5869) of `ikm` under `salt` and `info`.
///
/// # Errors
///
/// [`VaultError::KeyDerivationFailed`] when the output cannot be derived, for example when `out` is
/// longer than 255 SHA-256 blocks.
fn hkdf_sha256(salt: &[u8], ikm: &[u8], info: &[u8], out: &mut [u8]) -> Result<(), VaultError> {
    Salt::new(HKDF_SHA256, salt)
        .extract(ikm)
        .expand(&[info], OutputLen(out.len()))
        .map_err(|_| VaultError::KeyDerivationFailed)?
        .fill(out)
        .map_err(|_| VaultError::KeyDerivationFailed)
}
