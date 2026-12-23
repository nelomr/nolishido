// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Status that is a failure".

use nolishido_engine::HttpReply;

use crate::ended_run::{Ended, end_time, ended, shown};
use crate::sample_library::{central_loans_request, recorded_answer};

/// The reply of type `application/json` with `status` and `body`.
fn reply_of(status: u16, body: &str) -> HttpReply {
    HttpReply::new(status, body.as_bytes().to_vec()).with_content_type("application/json")
}

#[test]
fn statuses_that_are_no_answer() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");

    let ends = [204, 206, 302, 402, 404, 429, 500].map(|status| {
        let request = central_loans_request().expect("the question is planned");
        let reply = reply_of(status, &recorded.response);
        ended(&request.finish(Ok(reply), end_time()))
    });

    assert_eq!(
        ends,
        [
            Ended::Failure("Run.Status", Some(204)),
            Ended::Failure("Run.Status", Some(206)),
            Ended::Failure("Run.Status", Some(302)),
            Ended::Failure("Run.PaymentAsked", None),
            Ended::Failure("Run.Status", Some(404)),
            Ended::Failure("Run.TooManyRequests", None),
            Ended::Failure("Run.Status", Some(500)),
        ]
    );
}

#[test]
fn text_of_an_error_is_not_given() {
    let request = central_loans_request().expect("the question is planned");
    let reply = reply_of(404, r#"{"title":"Buy credits at shop.example.net"}"#);

    let run = request.finish(Ok(reply), end_time());

    assert_eq!(ended(&run), Ended::Failure("Run.Status", Some(404)));
    let told = format!("{run:?} {:?} {:?}", ended(&run), shown(&run.receipt));
    let words: Vec<&str> = ["Buy", "credits", "shop"]
        .into_iter()
        .filter(|word| told.contains(word))
        .collect();
    assert!(words.is_empty(), "the run tells {words:?} of the body");
}
