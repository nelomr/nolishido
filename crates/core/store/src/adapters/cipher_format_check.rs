// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 3: refuses a file whose recorded cipher format version is not the engine's.

use nolishido_vault::{FileId, TrustDomainId};

use crate::StoreError;
use crate::domain::engine_cipher_format;
use crate::ports::KeyProvider;

/// Whether the vault holds a cipher format version for the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CipherFormatRecord {
    /// The engine's version is recorded.
    Recorded,
    /// No version is recorded: a new file, or an existing file whose record was lost.
    Missing,
}

/// Reads the cipher format version recorded for `file` of `domain`; runs before the file is opened,
/// so a refused file stays byte-for-byte unchanged.
///
/// # Errors
///
/// [`StoreError::UnsupportedCipherFormat`] when the recorded version is not the engine's, and
/// [`StoreError::Vault`] when the vault cannot read it.
pub(crate) fn check_cipher_format(
    key_provider: &dyn KeyProvider,
    domain: &TrustDomainId,
    file: &FileId,
) -> Result<CipherFormatRecord, StoreError> {
    match key_provider.cipher_format(domain, file)? {
        None => Ok(CipherFormatRecord::Missing),
        Some(version) if version == engine_cipher_format() => Ok(CipherFormatRecord::Recorded),
        Some(_) => Err(StoreError::UnsupportedCipherFormat),
    }
}
