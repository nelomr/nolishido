// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Hybrid signature per key", with real keys generated at test time and the
//! `aws-lc-rs` adapters. Each refusal test also checks its GIVEN: the same key's envelope with
//! both signatures valid is accepted, so the refusal comes from the missing or invalid signature
//! and a verifier that refuses everything fails.

use nolishido_trust::TrustError;

use crate::generated_hybrid_key::GeneratedHybridKey;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};

fn assert_both_signatures_accepted(key: &GeneratedHybridKey) {
    let result = key.verify(&[key.ed25519_entry(), key.ml_dsa_65_entry()]);

    assert!(
        result.as_ref().is_ok_and(|verified| {
            verified.payload_type() == PACK_PAYLOAD_TYPE && verified.payload() == PAYLOAD
        }),
        "expected the envelope with both signatures valid accepted with its payload, got {result:?}"
    );
}

#[test]
fn both_signatures_valid_counts_the_key() {
    let key = GeneratedHybridKey::generate().expect("a hybrid key is generated and signs");

    assert_both_signatures_accepted(&key);
}

#[test]
fn missing_ml_dsa_65_signature_is_refused() {
    let key = GeneratedHybridKey::generate().expect("a hybrid key is generated and signs");

    let result = key.verify(&[key.ed25519_entry()]);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    assert_both_signatures_accepted(&key);
}

#[test]
fn missing_ed25519_signature_is_refused() {
    let key = GeneratedHybridKey::generate().expect("a hybrid key is generated and signs");

    let result = key.verify(&[key.ml_dsa_65_entry()]);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    assert_both_signatures_accepted(&key);
}

#[test]
fn invalid_ml_dsa_65_signature_is_refused() {
    let key = GeneratedHybridKey::generate().expect("a hybrid key is generated and signs");

    let result = key.verify(&[key.ed25519_entry(), key.invalid_ml_dsa_65_entry()]);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    assert_both_signatures_accepted(&key);
}
