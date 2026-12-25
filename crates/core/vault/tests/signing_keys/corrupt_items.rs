// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The item of a known key changed in one thing each time, so that it is not a valid item.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::known_item::{PUBLIC, SEED, item_text, known_item};

/// The public key of TEST 2 of RFC 8032, section 7.1: a good key, but not that of [`SEED`].
const OTHER_PUBLIC: [u8; 32] = [
    0x3d, 0x40, 0x17, 0xc3, 0xe8, 0x43, 0x89, 0x5a, 0x92, 0xb7, 0x0a, 0xa7, 0x4d, 0x1b, 0x7e, 0xbc,
    0x9c, 0x98, 0x2c, 0xcf, 0x2e, 0xc4, 0x96, 0x8c, 0xc0, 0xcd, 0x55, 0xf1, 0x2a, 0xf4, 0x66, 0x0c,
];

/// [`SEED`] with the highest bit of its first byte changed.
pub fn seed_with_another_first_bit() -> [u8; 32] {
    let mut seed = SEED;
    seed[0] ^= 0x80;
    seed
}

/// Each corrupt item of the signing key `first`, named by what was changed.
pub fn corrupt_items() -> Vec<(&'static str, String)> {
    let item = known_item();
    let seed = STANDARD.encode(SEED);
    let public = STANDARD.encode(PUBLIC);
    vec![
        ("`v` is 2", item.replace(r#""v":1"#, r#""v":2"#)),
        ("`algorithm` is `ed448`", item.replace("ed25519", "ed448")),
        (
            "`seed` has 31 bytes",
            item_text("first", &SEED[..31], &PUBLIC),
        ),
        (
            "`seed` has a `*` before it",
            item.replace(&seed, &format!("*{seed}")),
        ),
        (
            "`public_key` is missing",
            item.replace(&format!(r#","public_key":"{public}""#), ""),
        ),
        ("there is also `note`", item.replace('}', r#","note":"x"}"#)),
        ("the last `}` is missing", item.replace('}', "")),
        (
            "the first bit of the seed is another",
            item_text("first", &seed_with_another_first_bit(), &PUBLIC),
        ),
        (
            "the public key is that of TEST 2",
            item_text("first", &SEED, &OTHER_PUBLIC),
        ),
        (
            "the five values are in a list",
            format!(r#"[1,"ed25519","first","{seed}","{public}"]"#),
        ),
    ]
}
