// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenarios "Golden signed envelope verifies in Rust" (which also realizes "Pack signed by the SDK
//! is accepted by the Rust verifier") and "Golden tampered envelope is refused in Rust": each case
//! of `signed_packs.json` is verified by `verify_pack` against its publisher keys (the golden's
//! public keys under its key ids, with its threshold) and the record of its own envelope, with the
//! sample module built in and the real `AwsLcSha256`, `AwsLcEd25519` and `AwsLcMlDsa65`. The refused
//! case is checked to be the accepted case with one payload byte altered: the same keys and signatures,
//! and decoded payloads of equal length that differ in one byte.

use std::collections::{BTreeSet, HashSet};
use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_pack::{LoadRequest, PackError, verify_pack};
use nolishido_trust::{
    AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, Digest as _, KeyId, ModuleId, PackId, RoleKey,
    RoleKeys, SignatureAlgorithm, TrustError, Version,
};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::lowercase_hex::bytes_from_hex;

const SIGNED_PACK_VECTORS: &str = include_str!("../golden/signed_packs.json");
const SAMPLE_PACK: &str = include_str!("../golden/sample_pack.json");
/// The only module the sample pack requires.
const SAMPLE_MODULE: &str = "sample-module";
const ACCEPTED_CASE_ID: &str = "sdk-signed-sample-pack";
const REFUSED_CASE_ID: &str = "sdk-signed-sample-pack-payload-byte-altered";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedPackVectors {
    cases: Vec<SignedPackCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedPackCase {
    id: String,
    keys: Vec<GoldenKey>,
    threshold: NonZeroU32,
    envelope: Map<String, Value>,
    expected: Expected,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenKey {
    keyid: String,
    ed25519_hex: String,
    ml_dsa_65_hex: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Expected {
    Accepted,
    Refused,
}

/// The id and version of the sample pack the golden envelopes carry as payload.
#[derive(Deserialize)]
struct SamplePackIdentity {
    id: String,
    version: u64,
}

/// The case of `signed_packs.json` named `id`, once the whole file is checked: only known members
/// at the file, case and key levels, at least one case and unique case ids.
fn golden_case(id: &str) -> Result<SignedPackCase, String> {
    let vectors: SignedPackVectors = serde_json::from_str(SIGNED_PACK_VECTORS)
        .map_err(|error| format!("signed_packs.json: {error}"))?;
    if vectors.cases.is_empty() {
        return Err("signed_packs.json holds no case".to_owned());
    }
    let mut ids = HashSet::new();
    if let Some(duplicate) = vectors
        .cases
        .iter()
        .find(|case| !ids.insert(case.id.as_str()))
    {
        return Err(format!("duplicate case id {}", duplicate.id));
    }
    vectors
        .cases
        .into_iter()
        .find(|case| case.id == id)
        .ok_or_else(|| format!("signed_packs.json holds no case {id}"))
}

/// The publisher key of `key`: its lowercase-hex public keys under its golden key id, which must
/// be the key id computed from those public keys.
fn role_key(key: &GoldenKey) -> Result<RoleKey, String> {
    let ed25519 =
        bytes_from_hex(&key.ed25519_hex).map_err(|error| format!("ed25519_hex {error}"))?;
    let ml_dsa_65 =
        bytes_from_hex(&key.ml_dsa_65_hex).map_err(|error| format!("ml_dsa_65_hex {error}"))?;
    let id = KeyId::new(key.keyid.clone());
    let computed = KeyId::compute(&ed25519, &ml_dsa_65, &AwsLcSha256)
        .map_err(|error| format!("key id {}: {error:?}", key.keyid))?;
    if computed != id {
        return Err(format!(
            "key id {} is not the computed {computed:?}",
            key.keyid
        ));
    }
    Ok(RoleKey::new(id, ed25519, ml_dsa_65))
}

/// What a load of `case` is given: its publisher keys with its threshold, and its envelope
/// object serialized to bytes.
fn verification_inputs(case: &SignedPackCase) -> Result<(RoleKeys, Vec<u8>), String> {
    let keys = case
        .keys
        .iter()
        .map(role_key)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("case {}: {error}", case.id))?;
    let envelope = serde_json::to_vec(&case.envelope)
        .map_err(|error| format!("case {}: envelope {error}", case.id))?;
    Ok((RoleKeys::new(keys, case.threshold), envelope))
}

/// The request to load `envelope` with the keys of `publisher`, recorded with the id and version of
/// the sample pack and the SHA-256 of `envelope`, given the `built_in_modules`.
fn load_request<'a>(
    envelope: &'a [u8],
    publisher: &'a RoleKeys,
    built_in_modules: &'a BTreeSet<ModuleId>,
) -> Result<LoadRequest<'a>, String> {
    let sample: SamplePackIdentity =
        serde_json::from_str(SAMPLE_PACK).map_err(|error| format!("sample_pack.json: {error}"))?;
    let sha256 = AwsLcSha256
        .sha256(envelope)
        .map_err(|error| format!("SHA-256 of the envelope: {error:?}"))?;
    Ok(LoadRequest::new(
        PackId::new(sample.id),
        Version::new(sample.version),
        sha256,
        envelope,
        publisher,
    )
    .with_built_in_modules(built_in_modules))
}

/// The modules built in: the one the sample pack requires.
fn sample_modules() -> BTreeSet<ModuleId> {
    BTreeSet::from([ModuleId::new(SAMPLE_MODULE.to_owned())])
}

/// The bytes of `case`'s envelope `payload`, decoded from standard padded base64.
fn decoded_payload(case: &SignedPackCase) -> Result<Vec<u8>, String> {
    let payload = case
        .envelope
        .get("payload")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("case {}: envelope payload is not a string", case.id))?;
    STANDARD
        .decode(payload)
        .map_err(|error| format!("case {}: payload {error}", case.id))
}

#[test]
fn golden_signed_envelope_verifies_in_rust() {
    let case = golden_case(ACCEPTED_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(case.expected, Expected::Accepted, "case {}", case.id);
    let (publisher, envelope) =
        verification_inputs(&case).unwrap_or_else(|error| panic!("{error}"));
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    let built_in_modules = sample_modules();
    let request = load_request(&envelope, &publisher, &built_in_modules)
        .unwrap_or_else(|error| panic!("{error}"));

    let verified = verify_pack(&request, &AwsLcSha256, &algorithms)
        .expect("the golden envelope signed by the SDK is accepted");

    let sample: SamplePackIdentity =
        serde_json::from_str(SAMPLE_PACK).expect("sample_pack.json holds an id and a version");
    assert_eq!(verified.id(), &PackId::new(sample.id));
    assert_eq!(verified.version(), Version::new(sample.version));
}

#[test]
fn golden_tampered_envelope_is_refused_in_rust() {
    let case = golden_case(REFUSED_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(case.expected, Expected::Refused, "case {}", case.id);
    let accepted = golden_case(ACCEPTED_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        case.keys, accepted.keys,
        "the refused case has the accepted case's keys"
    );
    let accepted_signatures = accepted
        .envelope
        .get("signatures")
        .expect("the accepted case's envelope has signatures");
    assert_eq!(
        case.envelope.get("signatures"),
        Some(accepted_signatures),
        "the refused case has the accepted case's signatures"
    );
    let refused_payload = decoded_payload(&case).unwrap_or_else(|error| panic!("{error}"));
    let accepted_payload = decoded_payload(&accepted).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        refused_payload.len(),
        accepted_payload.len(),
        "the payloads have equal length"
    );
    let differing_bytes = refused_payload
        .iter()
        .zip(&accepted_payload)
        .filter(|(refused, original)| refused != original)
        .count();
    assert_eq!(
        differing_bytes, 1,
        "the payloads differ in exactly one byte"
    );
    let (publisher, envelope) =
        verification_inputs(&case).unwrap_or_else(|error| panic!("{error}"));
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    let built_in_modules = sample_modules();
    let request = load_request(&envelope, &publisher, &built_in_modules)
        .unwrap_or_else(|error| panic!("{error}"));

    let result = verify_pack(&request, &AwsLcSha256, &algorithms);

    assert!(
        matches!(result, Err(PackError::Trust(TrustError::ThresholdNotMet))),
        "expected Err(Trust(ThresholdNotMet)), got {result:?}"
    );
}
