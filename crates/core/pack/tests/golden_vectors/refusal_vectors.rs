// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "SDK refusal reproduces on the native verifier" (requirement "Same typed errors on
//! both hosts", G90, G97, G107): each case of `refusals.json` is validated by `validate_pack`
//! against its publisher's raw public key pairs and threshold, with the real `AwsLcEd25519`,
//! `AwsLcMlDsa65` and `AwsLcSha256`, and must be refused with the error code the case records,
//! which `@nolishido/pack-sdk` also gives through the wasm verifier.

use std::collections::{BTreeSet, HashSet};

use nolishido_pack::{PublisherKeyPair, validate_pack};
use nolishido_trust::{AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, SignatureAlgorithm};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::lowercase_hex::bytes_from_hex;

const REFUSAL_VECTORS: &str = include_str!("../golden/refusals.json");

/// The cases design.md "Formats" Golden refusal vectors names, `threshold-zero` included (G107).
const REFUSAL_CASE_IDS: [&str; 9] = [
    "envelope-unknown-member",
    "envelope-payload-not-base64",
    "payload-byte-altered",
    "wrong-payload-type",
    "manifest-unknown-member",
    "asset-data-not-base64",
    "unknown-format-version",
    "missing-disclaimer",
    "threshold-zero",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusalVectors {
    cases: Vec<RefusalCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusalCase {
    id: String,
    keys: Vec<GoldenKeyPair>,
    threshold: u32,
    envelope: Map<String, Value>,
    expected_error: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoldenKeyPair {
    ed25519_hex: String,
    ml_dsa_65_hex: String,
}

/// The raw public keys of a golden key pair, decoded from lowercase hex.
struct RawKeyPair {
    ed25519: Vec<u8>,
    ml_dsa_65: Vec<u8>,
}

/// The cases of `refusals.json`, once the whole file is checked: only known members at the file,
/// case and key levels, unique case ids, and exactly the cases design.md names.
fn refusal_cases() -> Result<Vec<RefusalCase>, String> {
    let vectors: RefusalVectors =
        serde_json::from_str(REFUSAL_VECTORS).map_err(|error| format!("refusals.json: {error}"))?;
    let mut ids = HashSet::new();
    if let Some(duplicate) = vectors
        .cases
        .iter()
        .find(|case| !ids.insert(case.id.as_str()))
    {
        return Err(format!("duplicate case id {}", duplicate.id));
    }
    let found: BTreeSet<&str> = ids.into_iter().collect();
    let named: BTreeSet<&str> = REFUSAL_CASE_IDS.into_iter().collect();
    if found != named {
        return Err(format!(
            "refusals.json holds the cases {found:?}, not {named:?}"
        ));
    }
    Ok(vectors.cases)
}

/// The raw public keys of `key`, refused unless both are lowercase hex of whole bytes.
fn raw_key_pair(key: &GoldenKeyPair) -> Result<RawKeyPair, String> {
    Ok(RawKeyPair {
        ed25519: bytes_from_hex(&key.ed25519_hex)
            .map_err(|error| format!("ed25519_hex {error}"))?,
        ml_dsa_65: bytes_from_hex(&key.ml_dsa_65_hex)
            .map_err(|error| format!("ml_dsa_65_hex {error}"))?,
    })
}

/// How `validate_pack` ended for `case` with the `aws-lc-rs` adapters: `accepted` or the refusal's
/// error code.
fn native_outcome(case: &RefusalCase) -> Result<String, String> {
    let raw_keys = case
        .keys
        .iter()
        .map(raw_key_pair)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("case {}: {error}", case.id))?;
    let publisher_keys: Vec<PublisherKeyPair<'_>> = raw_keys
        .iter()
        .map(|key| PublisherKeyPair {
            ed25519: &key.ed25519,
            ml_dsa_65: &key.ml_dsa_65,
        })
        .collect();
    let envelope = serde_json::to_vec(&case.envelope)
        .map_err(|error| format!("case {}: envelope {error}", case.id))?;
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
    Ok(
        match validate_pack(
            &envelope,
            &publisher_keys,
            case.threshold,
            &AwsLcSha256,
            &algorithms,
        ) {
            Ok(()) => "accepted".to_owned(),
            Err(error) => error.code(),
        },
    )
}

#[test]
fn sdk_refusal_reproduces_on_the_native_verifier() {
    let cases = refusal_cases().unwrap_or_else(|error| panic!("{error}"));

    let mismatches: Vec<String> = cases
        .iter()
        .map(|case| {
            let outcome = native_outcome(case).unwrap_or_else(|error| panic!("{error}"));
            (case, outcome)
        })
        .filter(|(case, outcome)| *outcome != case.expected_error)
        .map(|(case, outcome)| {
            format!(
                "case {}: expected {}, got {outcome}",
                case.id, case.expected_error
            )
        })
        .collect();

    assert_eq!(mismatches, Vec::<String>::new());
}
