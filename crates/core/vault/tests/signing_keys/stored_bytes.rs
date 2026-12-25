// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The bytes that a stored item holds, read here independently of the vault's reader.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// The bytes of `member` of the item `text`, `None` when `text` is not JSON or has no such member in
/// standard base64.
pub fn stored_bytes(text: &str, member: &str) -> Option<Vec<u8>> {
    let item: serde_json::Value = serde_json::from_str(text).ok()?;
    STANDARD.decode(item.get(member)?.as_str()?).ok()
}
