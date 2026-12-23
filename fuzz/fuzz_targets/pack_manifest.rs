// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is a pack payload.

#![no_main]

use std::collections::BTreeSet;

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{LastByteDigest, PACK_PAYLOAD_TYPE, test_role, with_accept_all, wrapped};
use nolishido_pack::{LoadRequest, PackError, VerifiedPack, verify_pack};
use nolishido_trust::{Digest as _, ModuleId, PackId, TrustError, Version};

const SEED: &[u8] = include_bytes!("../seeds/pack_manifest/valid");

fn call(input: &[u8]) -> Result<VerifiedPack, PackError> {
    let envelope = wrapped(PACK_PAYLOAD_TYPE, input);
    let sha256 = LastByteDigest
        .sha256(&envelope)
        .map_err(|_| TrustError::DigestUnavailable)?;
    let publisher_keys = test_role();
    let built_in_modules = BTreeSet::from([ModuleId::new("sample-module".to_owned())]);
    let request = LoadRequest::new(
        PackId::new("sample-pack".to_owned()),
        Version::new(1),
        sha256,
        &envelope,
        &publisher_keys,
    )
    .with_built_in_modules(&built_in_modules);
    with_accept_all(|algorithms| verify_pack(&request, &LastByteDigest, algorithms))
}

fn require_accepted_seed() {
    let Ok(_) = call(SEED) else {
        eprintln!("pack_manifest: the valid seed is refused");
        std::process::abort();
    };
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
