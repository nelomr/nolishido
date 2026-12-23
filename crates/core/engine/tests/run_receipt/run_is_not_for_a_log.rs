// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A run is not for a log".

use nolishido_engine::HttpReply;
use nolishido_pack::Mode;

use crate::ended_run::{answered, end_time};
use crate::sample_library::{central_loans_request, json_reply, recorded_answer};

#[test]
fn run_printed_for_a_developer() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let [request, other_request] =
        [(); 2].map(|()| central_loans_request().expect("the question is planned"));
    let reply = json_reply(recorded.response);
    let print_of_the_reply = format!("{reply:?}");
    let too_many = HttpReply::new(429, vec![]).with_retry_after("60");

    let run = request.finish(Ok(reply), end_time());
    let other_run = other_request.finish(Ok(too_many), end_time());

    let detail = answered(&run).map(|answered| answered.detail(Mode::Balanced));
    assert_eq!(
        [
            print_of_the_reply,
            format!("{:?}", run.outcome),
            format!("{detail:?}"),
            format!("{:?}", run.receipt),
            format!("{:?}", run.receipt.requests),
            format!("{:?}", other_run.outcome),
        ],
        [
            "HttpReply { status: 200, .. }",
            "Answered(Answered { .. })",
            "Some(Detail { .. })",
            "Receipt { requests: 1, .. }",
            "[SentRequest { .. }]",
            "Failed(TooManyRequests { retry_after: Some(60) })",
        ]
    );
}
