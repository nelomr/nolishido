// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Only the engine makes a plan". That no program writes one by itself, nor gives the engine a
//! catalog that was only read, are examples that do not compile, in the documentation of `Plan` and of
//! `Engine::plan`.

use crate::built_engine::sample_engine;
use crate::sample_pack::sample_pack;
use crate::shown_plan::{Shown, plan, shown};

#[test]
fn plan_of_the_sample_type() {
    let pack = sample_pack().expect("the sample pack loads");
    let engine = sample_engine();

    let plans = [(); 2].map(|()| plan(&engine, &pack, "branch-loans", &[("branch", "central")]));

    let expected = || Shown {
        publisher: "sample-publisher",
        pack: "sample-pack",
        version: 1,
        language: "en",
        type_id: "branch-loans",
        title: "Loans of a reader at a branch",
        scope: None,
        route: "/v1/branches/{branch}/loans",
        host: "api.example.org",
        address: "https://api.example.org/v1/branches/central/loans",
        values: vec![(
            "branch",
            "The branch to look up",
            "central",
            Some("central"),
            Some("Main Desk"),
        )],
        left_out: vec![("most", "The highest balance to accept", None)],
    };
    assert_eq!(
        plans.each_ref().map(|plan| plan.as_ref().map(shown)),
        [Ok(expected()), Ok(expected())]
    );
}
