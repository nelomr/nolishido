// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The writing of a keychain item document into a buffer of its exact length, which is wiped.

use serde::Serialize;
use zeroize::Zeroizing;

use crate::domain::{SecretDocument, VaultError};

/// A writer that keeps no bytes and only adds up how many it is given, so the document length is
/// measured before its buffer is allocated. It saturates instead of overflowing (a saturated length
/// cannot be reserved and is refused) and never fails.
struct ByteCount(usize);

impl std::io::Write for ByteCount {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.saturating_add(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The JSON document of `written`, in a zeroized buffer of its exact length.
///
/// The document is serialized twice: first into [`ByteCount`] to measure its exact length, then
/// into a zeroized buffer allocated once at that length and written through `&mut [u8]`, which
/// copies into the slice and can never grow it. A buffer that grows reallocates and leaves the
/// shorter copy of the key text in freed memory, out of reach of zeroization (CWE-244).
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when the document cannot be encoded, its buffer cannot be
/// reserved, or the second pass does not fill the buffer exactly; nothing is returned then.
pub(crate) fn measured_document(written: impl Serialize) -> Result<SecretDocument, VaultError> {
    let mut count = ByteCount(0);
    serde_json::to_writer(&mut count, &written).map_err(|_| VaultError::CorruptKeychainItem)?;
    let mut document = Zeroizing::new(Vec::new());
    document
        .try_reserve_exact(count.0)
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    document.resize(count.0, 0);
    let mut unwritten: &mut [u8] = document.as_mut_slice();
    serde_json::to_writer(&mut unwritten, &written).map_err(|_| VaultError::CorruptKeychainItem)?;
    if !unwritten.is_empty() {
        return Err(VaultError::CorruptKeychainItem);
    }
    Ok(SecretDocument::new(document))
}
