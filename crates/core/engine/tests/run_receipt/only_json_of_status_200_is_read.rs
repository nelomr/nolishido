// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Only JSON of status 200 is read".

use nolishido_engine::HttpReply;

use crate::ended_run::{Ended, end_time, ended};
use crate::sample_library::{central_loans_request, recorded_answer};

#[test]
fn types_of_a_reply() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let types = [
        Some("application/json"),
        Some("Application/JSON; charset=utf-8"),
        Some("application/json ;charset=utf-8"),
        Some("application/json;"),
        Some("application/json "),
        Some("text/html"),
        Some("application/json-seq"),
        Some("application/problem+json"),
        Some(""),
        None,
    ];

    let ends = types.map(|content_type| {
        let reply = HttpReply::new(200, recorded.response.clone().into_bytes());
        let reply = match content_type {
            Some(content_type) => reply.with_content_type(content_type),
            None => reply,
        };
        let request = central_loans_request().expect("the question is planned");
        ended(&request.finish(Ok(reply), end_time()))
    });

    let answer = || Ended::answer(&recorded.lines);
    let not_json = || Ended::Failure("Run.NotJson", None);
    assert_eq!(
        ends,
        [
            answer(),
            answer(),
            answer(),
            answer(),
            answer(),
            not_json(),
            not_json(),
            not_json(),
            not_json(),
            not_json(),
        ]
    );
}
