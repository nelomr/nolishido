// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fake signature algorithm: a signature is valid for algorithm A only when it
//! equals `wire_id(A) || public_key || message`, so it is bound to its algorithm, key and message.

use nolishido_trust::{AlgorithmId, SignatureAlgorithm};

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
            _ => "unknown",
        }
    }

    /// The only signature this fake accepts for `public_key` over `message`.
    pub fn sign(&self, public_key: &[u8], message: &[u8]) -> Vec<u8> {
        [self.wire_id().as_bytes(), public_key, message].concat()
    }
}

impl SignatureAlgorithm for FakeSignatureAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.0
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        signature == self.sign(public_key, message)
    }
}
