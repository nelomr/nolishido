// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "One plan gives one request". That a plan gives no second request, and that neither can be
//! copied, are examples that do not compile, in the documentation of `Plan` and of `PlannedRequest`.

use crate::built_engine::sample_engine;
use crate::sample_pack::sample_pack;
use crate::shown_plan::plan;

#[test]
fn request_is_what_the_plan_showed() {
    let pack = sample_pack().expect("the sample pack loads");

    let shown_and_taken = plan(
        &sample_engine(),
        &pack,
        "copy-status",
        &[("copy", "QA76.north")],
    )
    .map(|plan| {
        let shown = (plan.address().to_owned(), plan.host().as_str().to_owned());
        let request = plan.into_request();
        let taken = (
            request.address().to_owned(),
            request.host().as_str().to_owned(),
        );
        [shown, taken]
    });

    let expected = || {
        (
            "https://api.example.org/v1/copies?code=QA76&shelf=north".to_owned(),
            "api.example.org".to_owned(),
        )
    };
    assert_eq!(shown_and_taken, Ok([expected(), expected()]));
}
