// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is a root metadata payload.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{
    LastByteDigest, ROOT_PAYLOAD_TYPE, require_accepted_seeds, with_accept_all, wrapped,
};
use nolishido_trust::{TrustError, VerifiedRoot, verify_root};

const SEEDS: [(&str, &[u8]); 2] = [
    ("valid", include_bytes!("../seeds/root_metadata/valid")),
    (
        "threshold_two",
        include_bytes!("../seeds/root_metadata/threshold_two"),
    ),
];

fn call(input: &[u8]) -> Result<VerifiedRoot, TrustError> {
    let envelope = wrapped(ROOT_PAYLOAD_TYPE, input);
    with_accept_all(|algorithms| verify_root(&envelope, algorithms, &LastByteDigest))
}

fuzz_target!(
    init: require_accepted_seeds("root_metadata", &SEEDS, |seed| call(seed).is_ok()),
    |data: &[u8]| {
        let _ = call(data);
    }
);
