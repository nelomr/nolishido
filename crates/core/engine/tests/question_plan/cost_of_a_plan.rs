// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Cost of a plan".

use nolishido_engine::{Cost, Plan};

use crate::built_engine::sample_engine;
use crate::sample_pack::sample_pack;
use crate::shown_plan::plan;

#[test]
fn cost_is_no_charge() {
    let pack = sample_pack().expect("the sample pack loads");

    let plan = plan(
        &sample_engine(),
        &pack,
        "branch-loans",
        &[("branch", "central")],
    );

    assert_eq!(plan.as_ref().map(Plan::cost), Ok(Cost::NoCharge));
}
