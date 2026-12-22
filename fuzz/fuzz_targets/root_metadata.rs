// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is a root metadata payload.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{LastByteDigest, ROOT_PAYLOAD_TYPE, with_accept_all, wrapped};
use nolishido_trust::{TrustError, VerifiedRoot, verify_root};

const SEED: &[u8] = include_bytes!("../seeds/root_metadata/valid");

fn call(input: &[u8]) -> Result<VerifiedRoot, TrustError> {
    let envelope = wrapped(ROOT_PAYLOAD_TYPE, input);
    with_accept_all(|algorithms| verify_root(&envelope, algorithms, &LastByteDigest))
}

fn require_accepted_seed() {
    let Ok(_) = call(SEED) else {
        eprintln!("root_metadata: the valid seed is refused");
        std::process::abort();
    };
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
