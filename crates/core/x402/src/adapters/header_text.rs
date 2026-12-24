// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The text of a header: its limit and its base64.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::domain::X402Error;

/// The most characters of a header that is read.
const MOST_HEADER_CHARACTERS: usize = 16_384;

/// The bytes that `header` carries as base64 of the standard alphabet, with its padding and no bits left over.
/// The limit is checked before anything is decoded.
pub(super) fn decoded_header(header: &str) -> Result<Vec<u8>, X402Error> {
    if header.len() > MOST_HEADER_CHARACTERS {
        return Err(X402Error::TooLong);
    }
    STANDARD.decode(header).map_err(|_| X402Error::NotBase64)
}
