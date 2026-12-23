// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A reply says whether its body is read".

use nolishido_engine::HttpReply;

use crate::ended_run::{Ended, end_time, ended};
use crate::sample_library::{central_loans_request, json_reply, recorded_answer};

#[test]
fn replies_that_need_a_body_and_that_do_not() {
    let replies = [
        (200, Some("application/json")),
        (200, Some("Application/JSON; charset=utf-8")),
        (200, Some("text/html")),
        (200, None),
        (204, Some("application/json")),
        (402, Some("application/json")),
        (404, Some("application/json")),
        (429, Some("application/json")),
    ];

    let need_a_body = replies.map(|(status, content_type)| {
        let reply = HttpReply::new(status, vec![]);
        match content_type {
            Some(content_type) => reply.with_content_type(content_type),
            None => reply,
        }
        .needs_body()
    });

    assert_eq!(
        need_a_body,
        [true, true, false, false, false, false, false, false]
    );
}

#[test]
fn body_given_after_the_type() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let request = central_loans_request().expect("the question is planned");
    let reply = json_reply(vec![]);

    let run = request.finish(
        Ok(reply.with_body(recorded.response.into_bytes())),
        end_time(),
    );

    assert_eq!(ended(&run), Ended::answer(&recorded.lines));
}
