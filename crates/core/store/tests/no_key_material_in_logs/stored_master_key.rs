// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The master key a vault wrote to the fake keychain, read back from its item (the random bytes
//! port is sealed, so the test cannot know it any other way).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::KeychainStore;

use crate::memory_keychain::MemoryKeychain;

/// The 32 bytes of `master_key` in the item `account` of `service`, or why they cannot be read.
pub fn stored_master_key(
    keychain: &MemoryKeychain,
    service: &str,
    account: &str,
) -> Result<Vec<u8>, String> {
    let document = keychain
        .read(service, account)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("the keychain holds no item {account}"))?;
    let item: serde_json::Value =
        serde_json::from_slice(document.bytes()).map_err(|error| error.to_string())?;
    let encoded = item
        .get("master_key")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the item has no master_key text".to_owned())?;
    STANDARD.decode(encoded).map_err(|error| error.to_string())
}
