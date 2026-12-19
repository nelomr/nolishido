// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fake signature algorithm (design.md, G8): a signature is valid for algorithm A only when it
//! equals `SHA-256(wire_id(A) || public_key || message)`, so it is bound to its algorithm, key and
//! message. Its fixed length, like a real Ed25519 or ML-DSA-65 signature, keeps an envelope's size
//! close to its payload's, which the size limit scenarios need (task 8.3). This departs from the
//! byte copy of trust's fake (G5, G52), whose signature repeats the whole message.

use nolishido_trust::{AlgorithmId, AwsLcSha256, Digest as _, SignatureAlgorithm};

pub struct FakeSignatureAlgorithm(AlgorithmId);

impl FakeSignatureAlgorithm {
    pub fn ed25519() -> Self {
        Self(AlgorithmId::Ed25519)
    }

    pub fn ml_dsa_65() -> Self {
        Self(AlgorithmId::MlDsa65)
    }

    /// The algorithm id as it appears in an envelope's `alg` member.
    pub fn wire_id(&self) -> &'static str {
        match self.0 {
            AlgorithmId::Ed25519 => "ed25519",
            AlgorithmId::MlDsa65 => "ml-dsa-65",
        }
    }

    /// The only signature this fake accepts for `public_key` over `message`. An unavailable digest
    /// gives an empty signature, which `verify` never accepts, so the fixture is refused instead of
    /// accepted.
    pub fn sign(&self, public_key: &[u8], message: &[u8]) -> Vec<u8> {
        AwsLcSha256
            .sha256(&[self.wire_id().as_bytes(), public_key, message].concat())
            .map_or_else(|_| Vec::new(), Vec::from)
    }
}

impl SignatureAlgorithm for FakeSignatureAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.0
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        let expected = self.sign(public_key, message);
        !expected.is_empty() && signature == expected
    }
}
