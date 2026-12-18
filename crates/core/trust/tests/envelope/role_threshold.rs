// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Role threshold of distinct keys", with a role of two keys and threshold 2.

use nolishido_trust::TrustError;

use crate::signing_key::{SigningKey, THRESHOLD_TWO, accepted_with_payload, role, verify_for};

#[test]
fn below_threshold_is_refused() {
    let first_key = SigningKey::new(0x11);
    let second_key = SigningKey::new(0x22);
    let publishers = role(&[&first_key, &second_key], THRESHOLD_TWO);

    let result = verify_for(&publishers, &first_key.hybrid_entries());

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn repeated_key_id_counts_once() {
    let first_key = SigningKey::new(0x11);
    let second_key = SigningKey::new(0x22);
    let publishers = role(&[&first_key, &second_key], THRESHOLD_TWO);
    let signatures = [first_key.hybrid_entries(), first_key.hybrid_entries()].concat();

    let result = verify_for(&publishers, &signatures);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn threshold_of_distinct_keys_is_accepted() {
    let first_key = SigningKey::new(0x11);
    let second_key = SigningKey::new(0x22);
    let publishers = role(&[&first_key, &second_key], THRESHOLD_TWO);
    let signatures = [first_key.hybrid_entries(), second_key.hybrid_entries()].concat();

    let result = verify_for(&publishers, &signatures);

    assert!(
        accepted_with_payload(&result),
        "expected the envelope accepted with its payload, got {result:?}"
    );
}
