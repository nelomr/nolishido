// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the JSON of what a server says of a settlement; the target makes its header.

#![no_main]

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::require_accepted_seeds;
use nolishido_x402::{SettlementResponse, X402Error, parse_settlement_response};

const SEEDS: [(&str, &[u8]); 3] = [
    (
        "valid",
        include_bytes!("../seeds/settlement_response/valid"),
    ),
    (
        "pending",
        include_bytes!("../seeds/settlement_response/pending"),
    ),
    (
        "reason_with_spaces",
        include_bytes!("../seeds/settlement_response/reason_with_spaces"),
    ),
];

fn call(input: &[u8]) -> Result<SettlementResponse, X402Error> {
    parse_settlement_response(&STANDARD.encode(input))
}

fuzz_target!(
    init: require_accepted_seeds("settlement_response", &SEEDS, |seed| call(seed).is_ok()),
    |data: &[u8]| {
        let _ = call(data);
    }
);
