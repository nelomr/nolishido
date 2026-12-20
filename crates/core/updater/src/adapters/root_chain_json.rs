// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The chain file's format: a JSON array of the standard padded
//! base64 of each root envelope's JSON bytes, in order.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// The root envelopes the chain file `bytes` holds, in order, or `None` when the file is not a
/// JSON array of strict standard padded base64 strings: a malformed file is ignored as a whole.
pub(super) fn chain_envelopes(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let entries: Vec<String> = serde_json::from_slice(bytes).ok()?;
    entries
        .iter()
        .map(|entry| STANDARD.decode(entry).ok())
        .collect()
}

/// The chain file bytes holding `envelopes`, in order; `None` when they cannot be serialised.
pub(super) fn chain_file_bytes(envelopes: &[Vec<u8>]) -> Option<Vec<u8>> {
    let entries: Vec<String> = envelopes
        .iter()
        .map(|envelope| STANDARD.encode(envelope))
        .collect();
    serde_json::to_vec(&entries).ok()
}
