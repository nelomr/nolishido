// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! When the body of a reply is asked for, and how a run ends when the connection fails. Each plan is run over
//! a host that the test writes.

use nolishido_engine::Cost;

use crate::RequestError;
use crate::written_host::{WrittenHost, WrittenReply, recorded_loans};

/// The host that gives the recorded response of two loans with `status` and `content_type`.
fn host_with_loans_as(status: u16, content_type: Option<&'static str>) -> WrittenHost {
    WrittenHost::new(Ok(WrittenReply {
        status,
        content_type,
        retry_after: None,
        body: Ok(recorded_loans().response),
    }))
}

#[test]
fn reply_whose_body_is_not_asked_for() {
    let cases = [
        (404, Some("application/json"), ("Run.Status", Some(404))),
        (200, Some("text/html"), ("Run.NotJson", None)),
        (200, None, ("Run.NotJson", None)),
    ];

    for (status, content_type, failure) in cases {
        let host = host_with_loans_as(status, content_type);

        let run = host.ended_run_of_central_loans();

        assert_eq!(
            (run.outcome, host.body_limits()),
            (Err(failure), vec![]),
            "the outcome, and the limit of each body asked for, with status {status} and type {content_type:?}"
        );
    }
}

#[test]
fn reply_whose_body_is_asked_for() {
    let host = host_with_loans_as(200, Some("application/json; charset=utf-8"));

    let run = host.ended_run_of_central_loans();

    assert_eq!(
        (run.outcome, host.body_limits()),
        (Ok(recorded_loans().lines), vec![1_048_576]),
        "the outcome, and the limit of each body asked for"
    );
}

#[test]
fn host_that_asks_to_wait() {
    let host = WrittenHost::new(Ok(WrittenReply {
        status: 429,
        content_type: None,
        retry_after: Some("60"),
        body: Ok(vec![]),
    }));

    let run = host.ended_run_of_central_loans();

    assert_eq!(
        (run.outcome, host.asked().len()),
        (Err(("Run.TooManyRequests", Some(60))), 1),
        "the outcome, and how often the host was asked"
    );
}

#[test]
fn nothing_was_sent() {
    let failures = [
        RequestError::TlsUnavailable,
        RequestError::AddressRefused,
        RequestError::HeaderRefused,
        RequestError::HostNotPublic,
        RequestError::NotConnected,
    ];

    for failure in failures {
        let run = WrittenHost::new(Err(failure)).ended_run_of_central_loans();

        assert_eq!(
            (run.outcome, run.requests),
            (Err(("Run.NotSent", None)), vec![]),
            "the outcome, and the requests of the receipt, when the host fails with {failure:?}"
        );
    }
}

#[test]
fn request_that_left_or_may_have() {
    let with_body = |failure| Ok(WrittenReply::json(Err(failure)));
    let cases = [
        (
            "no whole reply",
            Err(RequestError::NoReply),
            "Run.Unanswered",
        ),
        (
            "a body that does not come whole",
            with_body(RequestError::NoReply),
            "Run.Unanswered",
        ),
        (
            "an encoded body",
            with_body(RequestError::BodyEncoded),
            "Run.Unanswered",
        ),
        (
            "a body over its limit",
            with_body(RequestError::BodyTooLong),
            "Run.TooLarge",
        ),
    ];

    for (case, reply, code) in cases {
        let run = WrittenHost::new(reply).ended_run_of_central_loans();

        assert_eq!(
            (run.outcome, run.requests),
            (
                Err((code, None)),
                vec![(
                    "api.example.org".to_owned(),
                    "/v1/branches/central/loans".to_owned(),
                    false,
                    Cost::NoCharge
                )]
            ),
            "the outcome, and the requests of the receipt, with {case}"
        );
    }
}
