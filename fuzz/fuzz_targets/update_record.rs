// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the bytes of an update record's file.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::require_accepted_seeds;
use nolishido_updater::UpdateRecord;

const SEEDS: [(&str, &[u8]); 2] = [
    ("valid", include_bytes!("../seeds/update_record/valid")),
    (
        "without_manifest",
        include_bytes!("../seeds/update_record/without_manifest"),
    ),
];

fn call(input: &[u8]) -> Option<UpdateRecord> {
    UpdateRecord::parse(input)
}

fuzz_target!(
    init: require_accepted_seeds("update_record", &SEEDS, |seed| call(seed).is_some()),
    |data: &[u8]| {
        let _ = call(data);
    }
);
