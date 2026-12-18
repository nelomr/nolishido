// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Small-order Ed25519 public keys refused", through `verify_envelope` with spy
//! signature algorithms. Each envelope is signed so that the fakes would verify it were the key
//! accepted, so a refusal can only come from the key-acceptance policy.
//!
//! The encodings are the seven entries of libsodium 1.0.20's blocklist
//! (`src/libsodium/crypto_core/ed25519/ref10/ed25519_ref10.c`, `ge25519_has_small_order`), each
//! also with the top bit of its last byte (the sign bit) set, since libsodium ignores that bit.
//! The two order-8 entries are written from the decimal y-coordinates in libsodium's comments,
//! as 32 little-endian bytes.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{KeyId, RoleKey, RoleKeys, SignatureAlgorithm, TrustError, verify_envelope};
use serde_json::json;

use crate::dsse_pae::dsse_v1_pae;
use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};
use crate::spy_signature_algorithm::SpySignatureAlgorithm;

const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;
const ML_DSA_65_PUBLIC_KEY_BYTE: u8 = 0xa5;
const SIGN_BIT: u8 = 0x80;

/// y = 0 (order 4).
const Y_ZERO: [u8; 32] = [0x00; 32];

/// y = 1, the identity point (order 1).
const Y_ONE: [u8; 32] = [
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// y = 2707385501144840649318225287225658788936804267575313519463743609750303402022 (order 8).
const Y_ORDER_8_FIRST: [u8; 32] = [
    0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0,
    0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05,
];

/// y = 55188659117513257062467267217118295137698188065244968500265048394206261417927 (order 8).
const Y_ORDER_8_SECOND: [u8; 32] = [
    0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f,
    0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0x7a,
];

/// y = p - 1, p = 2^255 - 19 (order 2).
const Y_P_MINUS_ONE: [u8; 32] = field_prime_plus(0xec);

/// y = p, a non-canonical encoding of y = 0 (order 4).
const Y_P: [u8; 32] = field_prime_plus(0xed);

/// y = p + 1, a non-canonical encoding of the identity point (order 1).
const Y_P_PLUS_ONE: [u8; 32] = field_prime_plus(0xee);

/// `p - 0xed + low`, little-endian: every byte of p = 2^255 - 19 but the lowest, which is `low`.
const fn field_prime_plus(low: u8) -> [u8; 32] {
    let mut encoding = [0xff; 32];
    encoding[0] = low;
    encoding[31] = 0x7f;
    encoding
}

const fn with_sign_bit(encoding: [u8; 32]) -> [u8; 32] {
    let mut signed = encoding;
    signed[31] |= SIGN_BIT;
    signed
}

/// Verifies against a one-key role with threshold 1 an envelope holding an Ed25519 and an
/// ML-DSA-65 signature for that key, both valid for the fakes, and checks the spec outcome: the
/// envelope is refused and neither port saw a call for the key.
fn assert_refused_before_verification(label: &str, ed25519_public_key: [u8; 32]) {
    let key_id = "cd".repeat(32);
    let ml_dsa_65_public_key = vec![ML_DSA_65_PUBLIC_KEY_BYTE; ML_DSA_65_PUBLIC_KEY_LEN];
    let ed25519 = SpySignatureAlgorithm::new(FakeSignatureAlgorithm::ed25519());
    let ml_dsa_65 = SpySignatureAlgorithm::new(FakeSignatureAlgorithm::ml_dsa_65());
    let pae = dsse_v1_pae(PACK_PAYLOAD_TYPE, PAYLOAD);
    let envelope = json!({
        "payloadType": PACK_PAYLOAD_TYPE,
        "payload": STANDARD.encode(PAYLOAD),
        "signatures": [
            {
                "alg": ed25519.fake().wire_id(),
                "keyid": key_id,
                "sig": STANDARD.encode(ed25519.fake().sign(&ed25519_public_key, &pae)),
            },
            {
                "alg": ml_dsa_65.fake().wire_id(),
                "keyid": key_id,
                "sig": STANDARD.encode(ml_dsa_65.fake().sign(&ml_dsa_65_public_key, &pae)),
            },
        ],
    })
    .to_string();
    let key = RoleKey::new(
        KeyId::new(key_id),
        ed25519_public_key.to_vec(),
        ml_dsa_65_public_key,
    );
    let role = RoleKeys::new(vec![key], NonZeroU32::MIN);
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];

    let result = verify_envelope(envelope.as_bytes(), &role, &algorithms);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "{label}: expected ThresholdNotMet, got {result:?}"
    );
    assert!(
        ed25519.called_with().is_empty() && ml_dsa_65.called_with().is_empty(),
        "{label}: expected no call to either port, got ed25519 {:?} and ml-dsa-65 {:?}",
        ed25519.called_with(),
        ml_dsa_65.called_with()
    );
}

#[test]
fn small_order_ed25519_public_key_is_refused_before_verification() {
    let small_order_keys = [
        ("y = 0", Y_ZERO),
        ("first order-8 y", Y_ORDER_8_FIRST),
        ("second order-8 y", Y_ORDER_8_SECOND),
        ("y = p - 1", Y_P_MINUS_ONE),
        ("y = p", Y_P),
    ];

    for (label, encoding) in small_order_keys {
        assert_refused_before_verification(label, encoding);
        assert_refused_before_verification(
            &format!("{label}, sign bit set"),
            with_sign_bit(encoding),
        );
    }
}

#[test]
fn identity_ed25519_public_key_is_refused_before_verification() {
    let identity_keys = [("y = 1", Y_ONE), ("y = p + 1", Y_P_PLUS_ONE)];

    for (label, encoding) in identity_keys {
        assert_refused_before_verification(label, encoding);
        assert_refused_before_verification(
            &format!("{label}, sign bit set"),
            with_sign_bit(encoding),
        );
    }
}
