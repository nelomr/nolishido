// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Pre-authentication encoding matches the golden vector" (Rust half).

use std::collections::HashSet;

use nolishido_trust::pre_authentication_encoding;
use serde::Deserialize;

use crate::lowercase_hex::{bytes_from_hex, hex_from_bytes};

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

#[test]
fn pre_authentication_encoding_matches_the_golden_vector() {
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
