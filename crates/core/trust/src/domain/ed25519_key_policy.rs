// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Whether an Ed25519 public key may be passed to the signature port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum KeyDecision {
    /// The key may be passed to the signature port.
    Allow,
    /// The key is refused; no signature made with it reaches the signature port.
    Refuse(KeyRefusal),
}

/// Why an Ed25519 public key was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum KeyRefusal {
    /// The identity point or another point of small order.
    SmallOrder,
}

/// The sign bit of an Ed25519 point encoding: the top bit of its last byte.
const SIGN_BIT: u8 = 0x80;

/// The small-order encodings of libsodium 1.0.20 `ge25519_has_small_order`
/// (`crypto_core/ed25519/ref10/ed25519_ref10.c`): little-endian y-coordinates, sign bit clear.
const SMALL_ORDER_ENCODINGS: [[u8; 32]; 7] = [
    // y = 0 (order 4)
    [0x00; 32],
    // y = 1, the identity point (order 1)
    [
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ],
    // y = 2707385501144840649318225287225658788936804267575313519463743609750303402022 (order 8)
    [
        0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98,
        0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53,
        0xfc, 0x05,
    ],
    // y = 55188659117513257062467267217118295137698188065244968500265048394206261417927 (order 8)
    [
        0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67,
        0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac,
        0x03, 0x7a,
    ],
    // y = p - 1, p = 2^255 - 19 (order 2)
    field_prime_with_low_byte(0xec),
    // y = p, a non-canonical y = 0 (order 4)
    field_prime_with_low_byte(0xed),
    // y = p + 1, a non-canonical identity point (order 1)
    field_prime_with_low_byte(0xee),
];

/// The little-endian encoding of p = 2^255 - 19 with its lowest byte replaced by `low`.
const fn field_prime_with_low_byte(low: u8) -> [u8; 32] {
    let mut encoding = [0xff; 32];
    encoding[0] = low;
    encoding[31] = 0x7f;
    encoding
}

/// The key-acceptance policy for a raw Ed25519 public key, applied before any signature made with
/// it reaches the signature port: a small-order encoding of either sign is refused. A key that is
/// not 32 bytes cannot match one and is allowed; the port then refuses it.
pub(crate) fn ed25519_key_decision(public_key: &[u8]) -> KeyDecision {
    match <[u8; 32]>::try_from(public_key) {
        Ok(encoding) if has_small_order(encoding) => KeyDecision::Refuse(KeyRefusal::SmallOrder),
        _ => KeyDecision::Allow,
    }
}

/// Whether `encoding`, with its sign bit ignored as libsodium does, is a small-order encoding.
fn has_small_order(mut encoding: [u8; 32]) -> bool {
    encoding[31] &= !SIGN_BIT;
    SMALL_ORDER_ENCODINGS.contains(&encoding)
}
