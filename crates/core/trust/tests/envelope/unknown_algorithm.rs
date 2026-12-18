// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown algorithm ignored". Each entry with an unknown `alg` names a key of the
//! role and carries that key's valid ML-DSA-65 signature, so it would count were its `alg` read
//! as a known one.

use nolishido_trust::TrustError;

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::signing_key::{
    SigningKey, THRESHOLD_ONE, THRESHOLD_TWO, UNKNOWN_ALGORITHM, accepted_with_payload, role,
    verify_for,
};

#[test]
fn entry_with_an_unknown_algorithm_is_ignored() {
    let key = SigningKey::new(0x11);
    let publishers = role(&[&key], THRESHOLD_ONE);
    let unknown_entry = key.entry(
        UNKNOWN_ALGORITHM,
        &key.signature(&FakeSignatureAlgorithm::ml_dsa_65()),
    );
    let signatures = [key.hybrid_entries().to_vec(), vec![unknown_entry]].concat();

    let result = verify_for(&publishers, &signatures);

    assert!(
        accepted_with_payload(&result),
        "expected the envelope accepted with its payload, got {result:?}"
    );
}

#[test]
fn entry_with_an_unknown_algorithm_never_counts_toward_a_threshold() {
    let first_key = SigningKey::new(0x11);
    let second_key = SigningKey::new(0x22);
    let publishers = role(&[&first_key, &second_key], THRESHOLD_TWO);
    let second_key_entries = vec![
        second_key.signed_entry(&FakeSignatureAlgorithm::ed25519()),
        second_key.entry(
            UNKNOWN_ALGORITHM,
            &second_key.signature(&FakeSignatureAlgorithm::ml_dsa_65()),
        ),
    ];
    let signatures = [first_key.hybrid_entries().to_vec(), second_key_entries].concat();

    let result = verify_for(&publishers, &signatures);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}
