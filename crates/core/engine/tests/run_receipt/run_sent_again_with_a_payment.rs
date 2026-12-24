// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Run of a request sent again with a payment".

use nolishido_engine::{Cost, HttpReply, NoReply};

use crate::ended_run::{END, Ended, ShownRequest, end_time, ended, shown};
use crate::sample_library::{central_loans_request, json_reply, recorded_answer};

/// The request for the loans at the branch `central`, as a receipt has it with `succeeded` and
/// `cost`.
fn sent(succeeded: bool, cost: Cost) -> ShownRequest<'static> {
    (
        "api.example.org",
        "/v1/branches/central/loans",
        succeeded,
        cost,
    )
}

#[test]
fn paid_request_that_gives_an_answer() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let request = central_loans_request().expect("the question is planned");

    let run = request.finish_paid(Ok(json_reply(recorded.response)), end_time());

    assert_eq!(ended(&run), Ended::answer(&recorded.lines));
    let receipt = shown(&run.receipt);
    assert_eq!(
        (receipt.at, receipt.requests),
        (
            END,
            vec![sent(false, Cost::NoCharge), sent(true, Cost::PaymentSent)]
        ),
        "at the time given, the first request failed with no charge, and the paid one gave \
         the answer"
    );
}

#[test]
fn paid_request_that_gives_none() {
    let replies = [
        Ok(HttpReply::new(402, vec![])),
        Ok(HttpReply::new(503, vec![])),
        Err(NoReply::Unanswered),
    ];

    let runs = replies.map(|reply| {
        let request = central_loans_request().expect("the question is planned");
        request.finish_paid(reply, end_time())
    });

    let both_failed = || vec![sent(false, Cost::NoCharge), sent(false, Cost::PaymentSent)];
    assert_eq!(
        runs.each_ref()
            .map(|run| (ended(run), shown(&run.receipt).requests)),
        [
            (Ended::Failure("Run.PaymentAsked", None), both_failed()),
            (Ended::Failure("Run.Status", Some(503)), both_failed()),
            (Ended::Failure("Run.Unanswered", None), both_failed()),
        ],
        "each lists the request with no charge and then the paid one, and both failed"
    );
}

#[test]
fn payment_that_never_left() {
    let request = central_loans_request().expect("the question is planned");

    let run = request.finish_paid(Err(NoReply::NotSent), end_time());

    assert_eq!(
        (ended(&run), shown(&run.receipt).requests),
        (
            Ended::Failure("Run.NotSent", None),
            vec![sent(false, Cost::NoCharge)]
        ),
        "only the request that went with no payment is listed"
    );
}
