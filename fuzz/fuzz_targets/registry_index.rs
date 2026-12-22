// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is a registry index payload.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{
    LastByteDigest, REGISTRY_INDEX_PAYLOAD_TYPE, publishers_list, trusted_root, with_accept_all,
    wrapped,
};
use nolishido_trust::{TrustError, VerifiedRegistryIndex, verify_registry_index};

const SEED: &[u8] = include_bytes!("../seeds/registry_index/valid");

fn call(input: &[u8]) -> Result<VerifiedRegistryIndex, TrustError> {
    let envelope = wrapped(REGISTRY_INDEX_PAYLOAD_TYPE, input);
    with_accept_all(|algorithms| {
        verify_registry_index(
            &envelope,
            trusted_root(),
            publishers_list(),
            algorithms,
            &LastByteDigest,
        )
    })
}

fn require_accepted_seed() {
    let Ok(_) = call(SEED) else {
        eprintln!("registry_index: the valid seed is refused");
        std::process::abort();
    };
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
