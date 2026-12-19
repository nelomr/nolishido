// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The committed Wycheproof mixed-order outcomes `tests/golden/wycheproof_acceptable.json`
//! (design.md "Formats" Wycheproof mixed-order outcomes, G95), read with the strictness of the
//! other golden runners: non-empty `cases`, unknown members refused, unique ids.

use std::collections::BTreeMap;

use serde::Deserialize;

pub const RECORDED_OUTCOMES: &str = include_str!("../golden/wycheproof_acceptable.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedOutcomes {
    pub cases: Vec<RecordedOutcome>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedOutcome {
    pub id: String,
    pub tc_id: u32,
    pub accepted: bool,
}

/// The recorded outcome of each Ed25519 tcId; refused when the file holds no case, when an id is
/// not `ed25519-tc-<tc_id>` or when a tcId repeats.
pub fn recorded_outcomes() -> Result<BTreeMap<u32, bool>, String> {
    let file: RecordedOutcomes = serde_json::from_str(RECORDED_OUTCOMES)
        .map_err(|error| format!("wycheproof_acceptable.json: {error}"))?;
    if file.cases.is_empty() {
        return Err("wycheproof_acceptable.json holds no case".to_owned());
    }
    let mut outcomes = BTreeMap::new();
    for case in file.cases {
        if case.id != format!("ed25519-tc-{}", case.tc_id) {
            return Err(format!(
                "case {}: id does not name tcId {}",
                case.id, case.tc_id
            ));
        }
        if outcomes.insert(case.tc_id, case.accepted).is_some() {
            return Err(format!("duplicate case id {}", case.id));
        }
    }
    Ok(outcomes)
}
