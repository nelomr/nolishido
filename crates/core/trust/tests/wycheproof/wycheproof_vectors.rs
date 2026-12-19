// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenarios "Wycheproof vectors reach the same outcome on both adapters", "Wycheproof vectors with
//! a context are refused" and "Mixed-order outcomes match the recorded file" (pack-authoring, G95),
//! native half: each vector through the generic native runner.

use crate::native_runner::mismatches;
use crate::recorded_outcomes::recorded_outcomes;
use crate::test_vector::{MappingRule, TestVector, wycheproof_vectors};

/// Ed25519 `acceptable` vectors with a small-order public key, tcId 152-159 (design.md Mapping).
const SMALL_ORDER_VECTORS: usize = 8;

/// ML-DSA-65 vectors with a non-empty context, the count design.md asserts (G95).
const CONTEXT_VECTORS: usize = 7;

fn vectors_of(vectors: &[TestVector], rule: MappingRule) -> Vec<&TestVector> {
    vectors
        .iter()
        .filter(|vector| vector.rule == rule)
        .collect()
}

#[test]
fn wycheproof_vectors_reach_the_same_outcome_on_both_adapters() {
    let vectors = wycheproof_vectors().unwrap_or_else(|error| panic!("{error}"));
    let small_order = vectors_of(&vectors, MappingRule::SmallOrderPublicKey);
    assert_eq!(
        small_order.len(),
        SMALL_ORDER_VECTORS,
        "small-order Ed25519 vectors"
    );

    let mut mismatched = mismatches(&vectors, |vector| vector.accepted);
    mismatched.extend(mismatches(small_order, |_| false));

    assert!(mismatched.is_empty(), "{}", mismatched.join("\n"));
}

#[test]
fn wycheproof_vectors_with_a_context_are_refused() {
    let vectors = wycheproof_vectors().unwrap_or_else(|error| panic!("{error}"));
    let with_context = vectors_of(&vectors, MappingRule::NonEmptyContext);
    assert_eq!(
        with_context.len(),
        CONTEXT_VECTORS,
        "ML-DSA-65 vectors with a context"
    );

    let mismatched = mismatches(with_context, |_| false);

    assert!(mismatched.is_empty(), "{}", mismatched.join("\n"));
}

#[test]
fn mixed_order_outcomes_match_the_recorded_file() {
    let vectors = wycheproof_vectors().unwrap_or_else(|error| panic!("{error}"));
    let recorded = recorded_outcomes().unwrap_or_else(|error| panic!("{error}"));
    let mixed_order = vectors_of(&vectors, MappingRule::MixedOrderPublicKey);
    let mut tc_ids: Vec<u32> = mixed_order.iter().map(|vector| vector.tc_id).collect();
    tc_ids.sort_unstable();
    assert_eq!(
        tc_ids,
        recorded.keys().copied().collect::<Vec<u32>>(),
        "one recorded outcome per mixed-order vector"
    );

    let mismatched = mismatches(mixed_order, |vector| {
        recorded.get(&vector.tc_id) == Some(&true)
    });

    assert!(mismatched.is_empty(), "{}", mismatched.join("\n"));
}
