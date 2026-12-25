// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain item of a known signing key: that of TEST 1 of RFC 8032, section 7.1, whose seed and
//! public key are public. The item is written here, independently of the vault's writer.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// The secret key of TEST 1.
pub const SEED: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// The public key of TEST 1.
pub const PUBLIC: [u8; 32] = [
    0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64, 0x07, 0x3a,
    0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68, 0xf7, 0x07, 0x51, 0x1a,
];

/// The text of the item of the signing key `name` with `seed` and `public`.
pub fn item_text(name: &str, seed: &[u8], public: &[u8]) -> String {
    format!(
        r#"{{"v":1,"algorithm":"ed25519","name":"{name}","seed":"{}","public_key":"{}"}}"#,
        STANDARD.encode(seed),
        STANDARD.encode(public)
    )
}

/// The text of the item of the signing key `first` with the key of TEST 1.
pub fn known_item() -> String {
    item_text("first", &SEED, &PUBLIC)
}
