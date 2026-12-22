// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashSet;

use super::{
    AlgorithmId, KeyDecision, KeyId, MalformedReason, RoleKey, RoleKeys, TrustError,
    ed25519_key_decision, pre_authentication_encoding,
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
    /// The envelope of `payload` under `payload_type` with `signatures`, one per key and algorithm.
    ///
    /// # Errors
    ///
    /// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when two signatures have the same
    /// known algorithm and the same key id.
    pub(crate) fn new(
        payload_type: String,
        payload: Vec<u8>,
        signatures: Vec<EnvelopeSignature>,
    ) -> Result<Self, TrustError> {
        require_distinct_signatures(&signatures)?;
        Ok(Self {
            payload_type,
            payload,
            signatures,
        })
    }

    /// The payload bytes, which must be of `payload_type`. The signatures are not checked yet: the
    /// bytes are not covered by a verified signature.
    ///
    /// # Errors
    ///
    /// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
    pub fn payload_of_type(&self, payload_type: &str) -> Result<&[u8], TrustError> {
        if self.payload_type == payload_type {
            Ok(&self.payload)
        } else {
            Err(TrustError::WrongPayloadType)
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

/// Requires one entry of `signatures` for each pair of a known algorithm and a key id, whatever the
/// signatures are worth; entries of an unknown algorithm are not compared.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] at the first pair already seen.
fn require_distinct_signatures(signatures: &[EnvelopeSignature]) -> Result<(), TrustError> {
    let mut seen = HashSet::with_capacity(signatures.len());
    let is_distinct = signatures
        .iter()
        .filter_map(|entry| Some((entry.algorithm?, &entry.key_id)))
        .all(|pair| seen.insert(pair));
    if is_distinct {
        Ok(())
    } else {
        Err(TrustError::Malformed(MalformedReason::Shape))
    }
}

/// An envelope whose signatures met its role's threshold; built only by the verifier.
#[derive(Debug)]
pub struct VerifiedEnvelope {
    payload_type: String,
    payload: Vec<u8>,
    signing_keys: Vec<KeyId>,
}

impl VerifiedEnvelope {
    pub(crate) fn new(payload_type: String, payload: Vec<u8>, signing_keys: Vec<KeyId>) -> Self {
        Self {
            payload_type,
            payload,
            signing_keys,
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

    /// The distinct keys of the role that signed, in no order; at least its threshold.
    #[must_use]
    pub fn signing_keys(&self) -> &[KeyId] {
        &self.signing_keys
    }

    /// The verified payload bytes and the keys that signed them, taken out of the envelope.
    pub(crate) fn into_parts(self) -> (Vec<u8>, Vec<KeyId>) {
        (self.payload, self.signing_keys)
    }
}

/// The algorithms of the hybrid pair: a key counts only with a valid signature for each.
const HYBRID_ALGORITHMS: [AlgorithmId; 2] = [AlgorithmId::Ed25519, AlgorithmId::MlDsa65];

/// Accepts `envelope` when at least the threshold of distinct keys of `role` have each a valid
/// signature over its pre-authentication encoding for each algorithm of the hybrid pair.
///
/// # Errors
///
/// [`TrustError::ThresholdNotMet`] when fewer distinct keys of the role have both signatures valid.
pub(crate) fn verify_signatures(
    envelope: SignedEnvelope,
    role: &RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedEnvelope, TrustError> {
    let message = pre_authentication_encoding(&envelope.payload_type, &envelope.payload);
    let signing_keys = signing_key_ids(&envelope.signatures, role, algorithms, &message);
    if role.threshold_met(signing_keys.len()) {
        let signing_keys = signing_keys.into_iter().cloned().collect();
        Ok(VerifiedEnvelope::new(
            envelope.payload_type,
            envelope.payload,
            signing_keys,
        ))
    } else {
        Err(TrustError::ThresholdNotMet)
    }
}

/// The distinct key ids of `role` whose keys signed `message` in `signatures`; a key id listed
/// several times is one key.
fn signing_key_ids<'role>(
    signatures: &[EnvelopeSignature],
    role: &'role RoleKeys,
    algorithms: &[&dyn SignatureAlgorithm],
    message: &[u8],
) -> HashSet<&'role KeyId> {
    role.keys()
        .iter()
        .filter(|key| key_signed(signatures, key, algorithms, message))
        .map(RoleKey::id)
        .collect()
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

/// Whether `entry` is an `id` signature under `key`'s key id that verifies for `key` through the
/// adapter for `id`; an entry of an unknown algorithm or of another key id never counts.
fn signature_verifies(
    id: AlgorithmId,
    entry: &EnvelopeSignature,
    key: &RoleKey,
    algorithms: &[&dyn SignatureAlgorithm],
    message: &[u8],
) -> bool {
    entry.algorithm == Some(id)
        && entry.key_id == *key.id()
        && algorithms
            .iter()
            .find(|algorithm| algorithm.id() == id)
            .is_some_and(|algorithm| {
                algorithm.verify(key.public_key(id), message, &entry.signature)
            })
}
