// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenarios "Envelope signed for another payload type is accepted by the Rust verifier" and
//! "Envelope assembled over an asynchronous signer is accepted by the Rust verifier": the root
//! metadata of `signed_envelopes.json`, written by `@nolishido/pack-sdk`, is accepted by
//! `verify_root`, lists exactly the golden root keys and becomes the primary root of
//! `TrustRoots`; each named case is then accepted by `TrustRoot::verify_for` for its role with the
//! real `AwsLcEd25519` and `AwsLcMlDsa65`.

use std::collections::{BTreeSet, HashSet};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, Role, SignatureAlgorithm, TrustRoots, verify_root,
};
use serde::Deserialize;
use serde_json::Value;

use crate::lowercase_hex::bytes_from_hex;

const SIGNED_ENVELOPE_VECTORS: &str = include_str!("../golden/signed_envelopes.json");
/// A release-manifest-type envelope signed by `signEnvelope`.
const RELEASE_CASE_ID: &str = "sdk-signed-release-manifest";
/// A timestamp-type envelope signed by `signEnvelope`.
const TIMESTAMP_CASE_ID: &str = "sdk-signed-timestamp";
/// A timestamp-type envelope assembled by `assembleEnvelope` over awaited `crypto.subtle.sign` signatures.
const ASYNC_TIMESTAMP_CASE_ID: &str = "webcrypto-assembled-timestamp";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedEnvelopeVectors {
    root: GoldenRoot,
    cases: Vec<SignedEnvelopeCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenRoot {
    keys: Vec<GoldenKey>,
    envelope: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenKey {
    keyid: String,
    ed25519_hex: String,
    ml_dsa_65_hex: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedEnvelopeCase {
    id: String,
    role: String,
    envelope: Value,
    expected: String,
}

/// A listed key: its key id and its raw Ed25519 and ML-DSA-65 public keys.
type ListedKey = (String, Vec<u8>, Vec<u8>);

/// The golden file, once checked: only known members, unique case ids, every case accepted.
fn golden_vectors() -> Result<SignedEnvelopeVectors, String> {
    let vectors: SignedEnvelopeVectors = serde_json::from_str(SIGNED_ENVELOPE_VECTORS)
        .map_err(|error| format!("signed_envelopes.json: {error}"))?;
    let mut ids = HashSet::new();
    if let Some(duplicate) = vectors
        .cases
        .iter()
        .find(|case| !ids.insert(case.id.as_str()))
    {
        return Err(format!("duplicate case id {}", duplicate.id));
    }
    if let Some(case) = vectors
        .cases
        .iter()
        .find(|case| case.expected != "accepted")
    {
        return Err(format!("case {}: expected {}", case.id, case.expected));
    }
    Ok(vectors)
}

/// The case named `id`, which the golden file must list.
fn golden_case<'a>(
    vectors: &'a SignedEnvelopeVectors,
    id: &str,
) -> Result<&'a SignedEnvelopeCase, String> {
    vectors
        .cases
        .iter()
        .find(|case| case.id == id)
        .ok_or_else(|| format!("signed_envelopes.json holds no case {id}"))
}

/// The bytes of `envelope`, which must be a JSON object (R40a).
fn envelope_bytes(envelope: &Value, owner: &str) -> Result<Vec<u8>, String> {
    if !envelope.is_object() {
        return Err(format!("{owner}: the envelope is not a JSON object"));
    }
    serde_json::to_vec(envelope).map_err(|error| format!("{owner}: {error}"))
}

/// The bytes of the standard padded base64 string `value`.
fn base64_bytes(value: &Value, owner: &str) -> Result<Vec<u8>, String> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("{owner} is not a string"))?;
    STANDARD
        .decode(text)
        .map_err(|error| format!("{owner}: {error}"))
}

/// The key `key` of the root metadata, with its public keys decoded.
fn listed_key(key: &Value) -> Result<ListedKey, String> {
    let keyid = key["keyid"].as_str().ok_or("a listed key has no key id")?;
    Ok((
        keyid.to_owned(),
        base64_bytes(&key["ed25519"], "a listed ed25519 key")?,
        base64_bytes(&key["ml_dsa_65"], "a listed ml_dsa_65 key")?,
    ))
}

/// Every key the root metadata in `envelope` lists, over all its roles.
fn keys_listed_by_the_root(envelope: &Value) -> Result<BTreeSet<ListedKey>, String> {
    let payload = base64_bytes(&envelope["payload"], "the root envelope payload")?;
    let metadata: Value =
        serde_json::from_slice(&payload).map_err(|error| format!("the root payload: {error}"))?;
    let roles = metadata["roles"]
        .as_object()
        .ok_or("the root metadata has no roles")?;
    roles
        .values()
        .flat_map(|role| role["keys"].as_array().cloned().unwrap_or_default())
        .map(|key| listed_key(&key))
        .collect()
}

/// The golden root keys, with their public keys decoded from lowercase hex.
fn golden_root_keys(keys: &[GoldenKey]) -> Result<BTreeSet<ListedKey>, String> {
    keys.iter()
        .map(|key| {
            Ok((
                key.keyid.clone(),
                bytes_from_hex(&key.ed25519_hex)?,
                bytes_from_hex(&key.ml_dsa_65_hex)?,
            ))
        })
        .collect()
}

/// The list of trust roots whose primary root is the golden root metadata, once it is accepted by
/// `verify_root` and found to list exactly the golden root keys.
fn golden_trust_roots(
    root: &GoldenRoot,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<TrustRoots, String> {
    let envelope = envelope_bytes(&root.envelope, "root")?;
    let verified = verify_root(&envelope, algorithms, &AwsLcSha256)
        .map_err(|error| format!("the golden root metadata is refused: {error:?}"))?;
    if keys_listed_by_the_root(&root.envelope)? != golden_root_keys(&root.keys)? {
        return Err("the root metadata lists other keys than the golden root keys".to_owned());
    }
    TrustRoots::new(verified)
        .map_err(|error| format!("the golden root metadata is no primary root: {error:?}"))
}

/// The role `case` names and its envelope bytes.
fn case_inputs(case: &SignedEnvelopeCase) -> Result<(Role, Vec<u8>), String> {
    let role = match case.role.as_str() {
        "release" => Role::Release,
        "timestamp" => Role::Timestamp,
        other => return Err(format!("case {}: unexpected role {other}", case.id)),
    };
    Ok((role, envelope_bytes(&case.envelope, &case.id)?))
}

/// Whether `case` names `role` and is accepted for `role` against the primary root of `roots`.
fn accepted_for(
    roots: &TrustRoots,
    case: &SignedEnvelopeCase,
    role: Role,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<(), String> {
    let (named, envelope) = case_inputs(case)?;
    if named != role {
        return Err(format!("case {}: names {named:?}, not {role:?}", case.id));
    }
    roots
        .primary()
        .verify_for(role, &envelope, algorithms)
        .map(|_| ())
        .map_err(|error| format!("case {}: refused for {role:?}: {error:?}", case.id))
}

#[test]
fn envelope_signed_for_another_payload_type_is_accepted_by_the_rust_verifier() {
    let vectors = golden_vectors().unwrap_or_else(|error| panic!("{error}"));
    let release = golden_case(&vectors, RELEASE_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    let timestamp =
        golden_case(&vectors, TIMESTAMP_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    let roots =
        golden_trust_roots(&vectors.root, &algorithms).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        accepted_for(&roots, release, Role::Release, &algorithms),
        Ok(())
    );
    assert_eq!(
        accepted_for(&roots, timestamp, Role::Timestamp, &algorithms),
        Ok(())
    );
}

#[test]
fn envelope_assembled_over_an_asynchronous_signer_is_accepted_by_the_rust_verifier() {
    let vectors = golden_vectors().unwrap_or_else(|error| panic!("{error}"));
    let assembled =
        golden_case(&vectors, ASYNC_TIMESTAMP_CASE_ID).unwrap_or_else(|error| panic!("{error}"));
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    let roots =
        golden_trust_roots(&vectors.root, &algorithms).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        accepted_for(&roots, assembled, Role::Timestamp, &algorithms),
        Ok(())
    );
}
