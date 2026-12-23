// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The limits of a pack: its bytes, those of each asset (MiB = 2^20 bytes) and the JSON values of its
//! manifest. Exactly the limit is accepted.

use super::{Oversize, PackError};

/// The most bytes that a signed pack may have, its envelope as a whole: 25 MiB (MiB = 2^20 bytes). A pack
/// of exactly this length is accepted.
pub const MOST_PACK_BYTES: usize = 26_214_400;

/// 5 MiB: the limit on the byte length of each decoded asset.
const ASSET_LIMIT: usize = 5_242_880;

/// The most JSON values a manifest holds, itself included and the value of its member `catalog` left out.
pub(crate) const MOST_MANIFEST_VALUES: usize = 200_000;

/// Accepts the pack envelope bytes when their length is at most 25 MiB.
///
/// # Errors
///
/// [`PackError::Oversized`] with [`Oversize::Pack`] when `envelope_len` is over the limit.
pub(crate) fn require_pack_size(envelope_len: usize) -> Result<(), PackError> {
    if envelope_len > MOST_PACK_BYTES {
        Err(PackError::Oversized {
            limit: Oversize::Pack,
        })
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
        Err(PackError::Oversized {
            limit: Oversize::Asset,
        })
    } else {
        Ok(())
    }
}

/// Accepts a manifest that holds no more JSON values than [`MOST_MANIFEST_VALUES`], as `is_over_limit`
/// says, before anything is built from them.
///
/// # Errors
///
/// [`PackError::Oversized`] with [`Oversize::Values`] when it holds more.
pub(crate) fn require_manifest_values(is_over_limit: bool) -> Result<(), PackError> {
    if is_over_limit {
        Err(PackError::Oversized {
            limit: Oversize::Values,
        })
    } else {
        Ok(())
    }
}
