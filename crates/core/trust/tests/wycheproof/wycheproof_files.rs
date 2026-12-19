// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Wycheproof vector files as C2SP publishes them (`testvectors_v1/`), read from
//! `third_party/wycheproof/` at the repository root with no network. A test entry holds only the
//! members the mapping knows: any other member is refused, so a new Wycheproof member cannot be
//! silently ignored.

use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;

pub const ED25519_FILE: &str = "ed25519_test.json";
pub const ML_DSA_65_FILE: &str = "mldsa_65_verify_test.json";

/// One Wycheproof vector file: its algorithm, its declared number of tests and its test groups.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorFile<G> {
    pub algorithm: String,
    pub number_of_tests: usize,
    pub test_groups: Vec<G>,
}

/// A group of `ed25519_test.json`: the Ed25519 public key its tests verify against.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ed25519Group {
    #[serde(rename = "type")]
    pub group_type: String,
    pub public_key: Ed25519PublicKey,
    pub tests: Vec<WycheproofTest>,
}

#[derive(Deserialize)]
pub struct Ed25519PublicKey {
    pub curve: String,
    pub pk: String,
}

/// A group of `mldsa_65_verify_test.json`: the raw ML-DSA-65 public key its tests verify against.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MlDsa65Group {
    #[serde(rename = "type")]
    pub group_type: String,
    pub public_key: String,
    pub tests: Vec<WycheproofTest>,
}

/// One Wycheproof test; `ctx` is the ML-DSA context, absent from most tests.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WycheproofTest {
    pub tc_id: u32,
    pub comment: String,
    pub flags: Vec<String>,
    pub msg: String,
    pub sig: String,
    pub result: String,
    pub ctx: Option<String>,
}

/// The vector file `name` of `third_party/wycheproof/`.
pub fn read_vector_file<G: DeserializeOwned>(name: &str) -> Result<VectorFile<G>, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third_party/wycheproof")
        .join(name);
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{name}: {error}"))
}
