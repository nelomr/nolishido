// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is a release manifest payload.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_updater::{ReleaseManifest, UpdaterError};

const SEED: &[u8] = include_bytes!("../seeds/release_manifest/valid");

fn call(input: &[u8]) -> Result<ReleaseManifest, UpdaterError> {
    ReleaseManifest::parse(input)
}

fn require_accepted_seed() {
    let Ok(_) = call(SEED) else {
        eprintln!("release_manifest: the valid seed is refused");
        std::process::abort();
    };
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
