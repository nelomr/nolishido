// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Run with no reply".

use nolishido_engine::{Cost, NoReply};

use crate::ended_run::{Ended, end_time, ended, shown};
use crate::sample_library::central_loans_request;

#[test]
fn request_that_was_not_sent_and_one_with_no_reply() {
    let runs = [NoReply::NotSent, NoReply::Unanswered].map(|no_reply| {
        let request = central_loans_request().expect("the question is planned");
        request.finish(Err(no_reply), end_time())
    });

    assert_eq!(
        runs.each_ref()
            .map(|run| (ended(run), shown(&run.receipt).requests)),
        [
            (Ended::Failure("Run.NotSent", None), vec![]),
            (
                Ended::Failure("Run.Unanswered", None),
                vec![(
                    "api.example.org",
                    "/v1/branches/central/loans",
                    false,
                    Cost::NoCharge
                )]
            ),
        ]
    );
}

#[test]
fn reply_whose_body_was_too_long_to_keep() {
    let request = central_loans_request().expect("the question is planned");

    let run = request.finish(Err(NoReply::BodyTooLong), end_time());

    assert_eq!(
        (ended(&run), shown(&run.receipt).requests),
        (
            Ended::Failure("Run.TooLarge", None),
            vec![(
                "api.example.org",
                "/v1/branches/central/loans",
                false,
                Cost::NoCharge
            )]
        )
    );
}
