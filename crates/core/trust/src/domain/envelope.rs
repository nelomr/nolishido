// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{
    AlgorithmId, KeyDecision, KeyId, RoleKey, RoleKeys, TrustError, ed25519_key_decision,
    pre_authentication_encoding,
};
use crate::ports::SignatureAlgorithm;

/// A well-formed envelope whose signatures are not checked yet.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignedEnvelope {
    payload_type: String,
    payload: Vec<u8>,
    signatures: Vec<EnvelopeSignature>,
}

impl SignedEnvelope {
    pub(crate) fn new(
        payload_type: String,
        payload: Vec<u8>,
        signatures: Vec<EnvelopeSignature>,
    ) -> Self {
        Self {
            payload_type,
            payload,
            signatures,
        }
    }
}

/// One `signatures[]` entry; `algorithm` is `None` when this build does not know its `alg`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvelopeSignature {
    algorithm: Option<AlgorithmId>,
    key_id: KeyId,
    signature: Vec<u8>,
}

impl EnvelopeSignature {
    pub(crate) fn new(algorithm: Option<AlgorithmId>, key_id: KeyId, signature: Vec<u8>) -> Self {
        Self {
            algorithm,
            key_id,
            signature,
        }
    }
}

/// An envelope whose signatures met its role's threshold; built only by the verifier.
#[derive(Debug)]
pub struct VerifiedEnvelope {
    payload_type: String,
    payload: Vec<u8>,
}

impl VerifiedEnvelope {
    pub(crate) fn new(payload_type: String, payload: Vec<u8>) -> Self {
        Self {
            payload_type,
            payload,
        }
    }

    /// The verified `payloadType`.
    #[must_use]
    pub fn payload_type(&self) -> &str {
        &self.payload_type
    }

    /// The verified payload bytes.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// The algorithms of the hybrid pair: a key counts only with a valid signature for each.
const HYBRID_ALGORITHMS: [AlgorithmId; 2] = [AlgorithmId::Ed25519, AlgorithmId::MlDsa65];

/// Accepts `envelope` when a key of `role` has a valid signature over its pre-authentication
/// encoding for each algorithm of the hybrid pair.
///
/// # Errors
///
/// [`TrustError::ThresholdNotMet`] when no key of the role has both signatures valid.
pub(crate) fn verify_signatures(
    envelope: SignedEnvelope,
    role: &RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedEnvelope, TrustError> {
    let message = pre_authentication_encoding(&envelope.payload_type, &envelope.payload);
    let signed = role
        .keys()
        .iter()
        .any(|key| key_signed(&envelope.signatures, key, algorithms, &message));
    if signed {
        Ok(VerifiedEnvelope::new(
            envelope.payload_type,
            envelope.payload,
        ))
    } else {
        Err(TrustError::ThresholdNotMet)
    }
}

/// Whether `key` passes the key-acceptance policy and has a valid signature in `signatures` for each
/// algorithm of the hybrid pair; a refused key never reaches either port.
fn key_signed(
    signatures: &[EnvelopeSignature],
    key: &RoleKey,
    algorithms: &[&dyn SignatureAlgorithm],
    message: &[u8],
) -> bool {
    ed25519_key_decision(key.public_key(AlgorithmId::Ed25519)) == KeyDecision::Allow
        && HYBRID_ALGORITHMS.iter().all(|&id| {
            signatures
                .iter()
                .any(|entry| signature_verifies(id, entry, key, algorithms, message))
        })
}

/// Whether `entry` is an `id` signature that verifies for `key` through the adapter for `id`.
fn signature_verifies(
    id: AlgorithmId,
    entry: &EnvelopeSignature,
    key: &RoleKey,
    algorithms: &[&dyn SignatureAlgorithm],
    message: &[u8],
) -> bool {
    entry.algorithm == Some(id)
        && algorithms
            .iter()
            .find(|algorithm| algorithm.id() == id)
            .is_some_and(|algorithm| {
                algorithm.verify(key.public_key(id), message, &entry.signature)
            })
}
