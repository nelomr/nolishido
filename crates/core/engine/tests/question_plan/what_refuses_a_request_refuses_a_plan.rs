// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What refuses a request refuses a plan".

use crate::built_engine::sample_engine;
use crate::sample_pack::sample_pack;
use crate::shown_plan::{refused_for, verdict};

#[test]
fn codes_of_a_request() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();
    let verdict_of = |type_id, given: &[(&str, &str)]| verdict(&engine, &pack, type_id, given);

    assert_eq!(
        [
            verdict_of("branch-hours", &[]),
            verdict_of("room-booking", &[]),
            verdict_of("branch-loans", &[]),
            verdict_of("branch-loans", &[("branch", "south")]),
        ],
        [
            Err(("Preview.UnknownType", None)),
            Err(("Preview.ListedOnly", None)),
            refused_for("Input.Missing", "branch"),
            refused_for("Input.Value", "branch"),
        ]
    );
}
