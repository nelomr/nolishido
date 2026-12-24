// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 10: records the engine's cipher format version when none was recorded.

use nolishido_vault::{FileId, TrustDomainId};

use crate::StoreError;
use crate::adapters::cipher_format_check::CipherFormatRecord;
use crate::domain::engine_cipher_format;
use crate::ports::KeyProvider;

/// Records the engine's version for `file` of `domain` when `record` is
/// [`CipherFormatRecord::Missing`]; runs after the key is verified.
///
/// # Errors
///
/// [`StoreError::Vault`] when the vault cannot record the version.
pub(crate) fn record_missing_cipher_format(
    key_provider: &dyn KeyProvider,
    domain: &TrustDomainId,
    file: &FileId,
    record: CipherFormatRecord,
) -> Result<(), StoreError> {
    if record == CipherFormatRecord::Missing {
        key_provider.record_cipher_format(domain, file, engine_cipher_format())?;
    }
    Ok(())
}
