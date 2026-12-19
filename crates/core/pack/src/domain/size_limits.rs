// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The pack size limits (G37): MiB = 2^20 bytes; exactly the limit is accepted.

use super::{Oversize, PackError};

/// 25 MiB: the limit on the byte length of the pack envelope bytes.
const PACK_LIMIT: usize = 26_214_400;

/// 5 MiB: the limit on the byte length of each decoded asset.
const ASSET_LIMIT: usize = 5_242_880;

/// Accepts the pack envelope bytes when their length is at most 25 MiB.
///
/// # Errors
///
/// [`PackError::Oversized`] with [`Oversize::Pack`] when `envelope_len` is over the limit.
pub(crate) fn require_pack_size(envelope_len: usize) -> Result<(), PackError> {
    if envelope_len > PACK_LIMIT {
        Err(PackError::Oversized(Oversize::Pack))
    } else {
        Ok(())
    }
}

/// Accepts a decoded asset when its length is at most 5 MiB.
///
/// # Errors
///
/// [`PackError::Oversized`] with [`Oversize::Asset`] when `decoded_len` is over the limit.
pub(crate) fn require_asset_size(decoded_len: usize) -> Result<(), PackError> {
    if decoded_len > ASSET_LIMIT {
        Err(PackError::Oversized(Oversize::Asset))
    } else {
        Ok(())
    }
}
