// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain item of one trust domain, written in the format of storage.md "Keys":
//! `{"v":1,"master_key":"<standard base64 of 32 bytes>","files":{}}`, for pre-seeding a keychain.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use zeroize::Zeroizing;

/// The keychain item holding `master_key` and no recorded cipher format version.
pub fn master_key_item(master_key: &[u8; 32]) -> Zeroizing<Vec<u8>> {
    let item = Zeroizing::new(format!(
        r#"{{"v":1,"master_key":"{}","files":{{}}}}"#,
        STANDARD.encode(master_key)
    ));
    Zeroizing::new(item.as_bytes().to_vec())
}
