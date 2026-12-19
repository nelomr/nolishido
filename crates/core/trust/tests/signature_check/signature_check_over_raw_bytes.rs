// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Signature check over raw bytes" (pack-authoring, G94). The whole small-order and
//! identity key table is covered through `verify_envelope` by the envelope tests; here one
//! small-order key shows that `verify_signature` applies the same policy before the port.

use nolishido_trust::{AlgorithmId, SignatureAlgorithm, verify_signature};

use crate::accepting_signature_algorithm::AcceptingSignatureAlgorithm;

/// The first order-8 entry of libsodium 1.0.20's small-order blocklist
/// (`ge25519_has_small_order`), y = 2707385501144840649318225287225658788936804267575313519463743609750303402022
/// as 32 little-endian bytes.
const SMALL_ORDER_ED25519_PUBLIC_KEY: [u8; 32] = [
    0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0,
    0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05,
];

const MESSAGE: &[u8] = b"raw message signed outside any envelope";

const ED25519_SIGNATURE_LEN: usize = 64;
const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;
const ML_DSA_65_SIGNATURE_LEN: usize = 3309;

#[test]
fn small_order_key_is_refused_before_the_port() {
    let ed25519 = AcceptingSignatureAlgorithm::ed25519();
    let algorithms: [&dyn SignatureAlgorithm; 1] = [&ed25519];
    let signature = [0x5a; ED25519_SIGNATURE_LEN];

    let valid = verify_signature(
        AlgorithmId::Ed25519,
        &SMALL_ORDER_ED25519_PUBLIC_KEY,
        MESSAGE,
        &signature,
        &algorithms,
    );

    assert!(!valid, "expected the small-order key refused as invalid");
    assert!(
        ed25519.called_with().is_empty(),
        "expected no call to the Ed25519 adapter, got {:?}",
        ed25519.called_with()
    );
}

/// The only adapter accepts every signature, so the ML-DSA-65 signature would pass were the check
/// answered by an adapter of another algorithm; a refusal can only come from the missing adapter.
#[test]
fn signature_check_without_an_adapter_for_its_algorithm_is_refused() {
    let ed25519 = AcceptingSignatureAlgorithm::ed25519();
    let algorithms: [&dyn SignatureAlgorithm; 1] = [&ed25519];
    let public_key = [0xa5; ML_DSA_65_PUBLIC_KEY_LEN];
    let signature = [0x3c; ML_DSA_65_SIGNATURE_LEN];

    let valid = verify_signature(
        AlgorithmId::MlDsa65,
        &public_key,
        MESSAGE,
        &signature,
        &algorithms,
    );

    assert!(!valid, "expected the ML-DSA-65 check refused as invalid");
}
