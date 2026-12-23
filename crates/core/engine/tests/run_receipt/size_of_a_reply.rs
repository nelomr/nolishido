// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Size of a reply".

use nolishido_engine::HttpReply;

use crate::ended_run::{Ended, end_time, ended};
use crate::sample_library::{central_loans_request, recorded_answer};

/// The most bytes of a body that is read.
const LIMIT: usize = 1_048_576;

#[test]
fn body_up_to_the_limit() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let replies = [
        ("application/json", LIMIT),
        ("application/json", LIMIT + 1),
        ("text/html", LIMIT + 1),
    ];

    let ends = replies.map(|(content_type, bytes)| {
        let mut body = recorded.response.clone().into_bytes();
        body.resize(bytes, b' ');
        let reply = HttpReply::new(200, body).with_content_type(content_type);
        let request = central_loans_request().expect("the question is planned");
        ended(&request.finish(Ok(reply), end_time()))
    });

    assert_eq!(
        ends,
        [
            Ended::answer(&recorded.lines),
            Ended::Failure("Run.TooLarge", None),
            Ended::Failure("Run.NotJson", None),
        ]
    );
}
