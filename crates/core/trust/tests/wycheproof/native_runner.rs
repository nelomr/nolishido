// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The generic native runner: any test vector through the verifier's signature check
//! (`verify_signature`, G94) with the `aws-lc-rs` adapters. Adding vectors never edits it.

use nolishido_trust::{AwsLcEd25519, AwsLcMlDsa65, SignatureAlgorithm, verify_signature};

use crate::test_vector::TestVector;

/// Whether the verifier's signature check accepts `vector` with the native adapters.
pub fn native_outcome(vector: &TestVector) -> bool {
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    verify_signature(
        vector.alg,
        &vector.public_key,
        &vector.message,
        &vector.signature,
        &algorithms,
    )
}

/// One line for each of `vectors` whose native outcome is not `expected` of it.
pub fn mismatches<'a>(
    vectors: impl IntoIterator<Item = &'a TestVector>,
    expected: impl Fn(&TestVector) -> bool,
) -> Vec<String> {
    vectors
        .into_iter()
        .filter(|vector| native_outcome(vector) != expected(vector))
        .map(|vector| {
            format!(
                "{} ({:?}, {:?}): expected accepted = {}",
                vector.id,
                vector.rule,
                vector.comment,
                expected(vector)
            )
        })
        .collect()
}
