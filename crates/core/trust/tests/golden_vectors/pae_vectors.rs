// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Pre-authentication encoding matches the golden vector" (Rust half).

use std::collections::HashSet;
use std::fmt::Write;

use nolishido_trust::pre_authentication_encoding;
use serde::Deserialize;

const PAE_VECTORS: &str = include_str!("../golden/pae.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaeVectors {
    cases: Vec<PaeCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaeCase {
    id: String,
    payload_type: String,
    payload_hex: String,
    pae_hex: String,
}

fn bytes_from_hex(hex: &str) -> Result<Vec<u8>, String> {
    let lowercase = hex
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !lowercase || !hex.len().is_multiple_of(2) {
        return Err(format!("not lowercase hex of whole bytes: {hex:?}"));
    }
    (0..hex.len())
        .step_by(2)
        .map(|start| {
            u8::from_str_radix(&hex[start..start + 2], 16).map_err(|error| error.to_string())
        })
        .collect()
}

fn hex_from_bytes(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

#[test]
fn pre_authentication_encoding_matches_the_golden_vectors() {
    let vectors: PaeVectors =
        serde_json::from_str(PAE_VECTORS).expect("pae.json holds only known members");
    assert!(!vectors.cases.is_empty(), "pae.json holds no case");
    let mut ids = HashSet::new();
    let mut mismatches = Vec::new();

    for case in &vectors.cases {
        assert!(
            ids.insert(case.id.as_str()),
            "duplicate case id {}",
            case.id
        );
        let payload = bytes_from_hex(&case.payload_hex)
            .unwrap_or_else(|error| panic!("case {}: payload_hex {error}", case.id));
        let expected = bytes_from_hex(&case.pae_hex)
            .unwrap_or_else(|error| panic!("case {}: pae_hex {error}", case.id));
        let actual = pre_authentication_encoding(&case.payload_type, &payload);
        if actual != expected {
            mismatches.push(format!(
                "case {}: expected {}, got {}",
                case.id,
                case.pae_hex,
                hex_from_bytes(&actual)
            ));
        }
    }

    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
