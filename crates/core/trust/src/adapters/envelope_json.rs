// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The envelope's JSON wire format, mapped to domain types (anti-corruption layer).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;

use super::json_object::JsonObject;
use crate::domain::{
    AlgorithmId, EnvelopeSignature, KeyId, MalformedReason, SignedEnvelope, TrustError,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnvelopeDto {
    #[serde(rename = "payloadType")]
    payload_type: String,
    payload: String,
    signatures: Vec<JsonObject<SignatureDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignatureDto {
    alg: String,
    keyid: String,
    sig: String,
}

/// Parses `envelope` and decodes its base64 members strictly (standard alphabet, canonical
/// padding, no trailing bits). The signatures are not checked yet: only
/// [`verify_envelope`](crate::verify_envelope) checks them.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when the input is not JSON or does not
/// match the envelope format, and with [`MalformedReason::Base64`] when a `payload` or `sig` is not
/// strict base64.
pub fn parse_envelope(envelope: &[u8]) -> Result<SignedEnvelope, TrustError> {
    let JsonObject(dto) = serde_json::from_slice::<JsonObject<EnvelopeDto>>(envelope)
        .map_err(|_| TrustError::Malformed(MalformedReason::Shape))?;
    let payload = decode_base64(&dto.payload)?;
    let signatures = dto
        .signatures
        .into_iter()
        .map(signature)
        .collect::<Result<_, _>>()?;
    Ok(SignedEnvelope::new(dto.payload_type, payload, signatures))
}

/// Parses `envelope`, takes its payload with `payload` (which checks the payload type) and
/// parses that payload with `parse_payload`; the signatures are not checked yet.
///
/// # Errors
///
/// As [`parse_envelope`], then whatever `payload` and `parse_payload` refuse.
pub(super) fn parse_signed<T>(
    envelope: &[u8],
    payload: impl FnOnce(&SignedEnvelope) -> Result<&[u8], TrustError>,
    parse_payload: impl FnOnce(&[u8]) -> Result<T, TrustError>,
) -> Result<(SignedEnvelope, T), TrustError> {
    let envelope = parse_envelope(envelope)?;
    let parsed = parse_payload(payload(&envelope)?)?;
    Ok((envelope, parsed))
}

fn signature(JsonObject(dto): JsonObject<SignatureDto>) -> Result<EnvelopeSignature, TrustError> {
    Ok(EnvelopeSignature::new(
        algorithm_id(&dto.alg),
        KeyId::new(dto.keyid),
        decode_base64(&dto.sig)?,
    ))
}

/// The algorithm a wire id names, `None` for an id this build does not know.
fn algorithm_id(wire_id: &str) -> Option<AlgorithmId> {
    match wire_id {
        "ed25519" => Some(AlgorithmId::Ed25519),
        "ml-dsa-65" => Some(AlgorithmId::MlDsa65),
        _ => None,
    }
}

/// Decodes `encoded` strictly (standard alphabet, canonical padding, no trailing bits).
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Base64`] when `encoded` is not strict base64.
pub(super) fn decode_base64(encoded: &str) -> Result<Vec<u8>, TrustError> {
    STANDARD
        .decode(encoded)
        .map_err(|_| TrustError::Malformed(MalformedReason::Base64))
}
