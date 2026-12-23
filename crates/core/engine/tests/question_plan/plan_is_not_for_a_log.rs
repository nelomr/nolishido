// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A plan is not for a log".

use nolishido_engine::PlanRequest;

use crate::built_engine::sample_engine;
use crate::sample_pack::sample_pack;
use crate::shown_plan::{refused, values};

#[test]
fn plan_printed_for_a_developer() {
    let pack = sample_pack().expect("the sample pack loads");
    let given = values(&[("branch", "main desk"), ("most", "5.00")]);
    let asked = PlanRequest::new("branch-loans", "en", &given);

    let prints = sample_engine()
        .plan(&pack, &asked)
        .map(|plan| {
            [
                format!("{asked:?}"),
                format!("{plan:?}"),
                format!("{:?}", plan.inputs()[0]),
                format!("{:?}", plan.into_request()),
            ]
        })
        .map_err(|refusal| refused(&refusal));

    let of_types_alone = [
        "PlanRequest { .. }",
        "Plan { .. }",
        "PlannedInput { .. }",
        "PlannedRequest { .. }",
    ];
    assert_eq!(prints, Ok(of_types_alone.map(str::to_owned)));
}
