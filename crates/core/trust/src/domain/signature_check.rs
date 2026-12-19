// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{AlgorithmId, KeyDecision, ed25519_key_decision};
use crate::ports::SignatureAlgorithm;

/// Checks one signature of `alg` over the raw `message`, outside any envelope.
///
/// For [`AlgorithmId::Ed25519`] the key-acceptance policy runs first: a refused public key
/// answers `false` and never reaches a signature port. Then the adapter in `algorithms` whose
/// `id()` is `alg` answers; with no such adapter the answer is `false`. ML-DSA-65 verifies with
/// the empty context, since the port has no context argument.
#[must_use]
pub fn verify_signature(
    alg: AlgorithmId,
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    algorithms: &[&dyn SignatureAlgorithm],
) -> bool {
    key_accepted(alg, public_key)
        && algorithms
            .iter()
            .find(|algorithm| algorithm.id() == alg)
            .is_some_and(|algorithm| algorithm.verify(public_key, message, signature))
}

/// Whether `public_key` passes the key-acceptance policy of `alg`; only Ed25519 keys have one.
fn key_accepted(alg: AlgorithmId, public_key: &[u8]) -> bool {
    alg != AlgorithmId::Ed25519 || ed25519_key_decision(public_key) == KeyDecision::Allow
}
