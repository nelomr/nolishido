// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A question can be planned again".

use nolishido_engine::{Plan, PlanRequest};
use serde_json::json;

use crate::built_engine::sample_engine;
use crate::sample_pack::{BRANCH_LOANS, sample_pack, sample_pack_with};
use crate::shown_plan::{Refused, plan, refused, shown};

#[test]
fn planned_again() {
    let first_version = sample_pack().expect("version 1 loads");
    let second_version = sample_pack_with(|manifest| {
        manifest["version"] = json!(2);
        manifest["catalog"]["types"][BRANCH_LOANS]["routes"] =
            json!(["/v2/branches/{branch}/loans"]);
    })
    .expect("version 2 loads");
    let engine = sample_engine();
    let first = plan(
        &engine,
        &first_version,
        "branch-loans",
        &[("branch", "main desk")],
    );

    let again: Vec<Result<Plan, Refused>> = first
        .iter()
        .flat_map(|plan| {
            let request = PlanRequest::new(plan.type_id(), plan.language(), plan.given());
            [&first_version, &second_version].map(|pack| {
                engine
                    .plan(pack, &request)
                    .map_err(|refusal| refused(&refusal))
            })
        })
        .collect();

    let versions_and_addresses: Vec<_> = again
        .iter()
        .map(|plan| {
            plan.as_ref()
                .map(|plan| (plan.version().get(), plan.address()))
        })
        .collect();
    assert_eq!(
        versions_and_addresses,
        [
            Ok((1, "https://api.example.org/v1/branches/central/loans")),
            Ok((2, "https://api.example.org/v2/branches/central/loans")),
        ]
    );
    assert_eq!(
        again[0].as_ref().map(shown),
        first.as_ref().map(shown),
        "the plan made again with the same version"
    );
}
