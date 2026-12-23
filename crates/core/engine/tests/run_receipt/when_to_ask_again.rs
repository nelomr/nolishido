// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "When to ask again".

use nolishido_engine::HttpReply;

use crate::ended_run::{Ended, end_time, ended};
use crate::sample_library::central_loans_request;

#[test]
fn seconds_to_wait() {
    let asked = [
        Some("0"),
        Some("86400"),
        Some("86401"),
        Some("-1"),
        Some("+60"),
        Some("1.5"),
        Some("000060"),
        Some("Wed, 21 Oct 2030 07:28:00 GMT"),
        None,
    ];

    let ends = asked.map(|retry_after| {
        let reply = HttpReply::new(429, vec![]);
        let reply = match retry_after {
            Some(retry_after) => reply.with_retry_after(retry_after),
            None => reply,
        };
        let request = central_loans_request().expect("the question is planned");
        ended(&request.finish(Ok(reply), end_time()))
    });

    assert_eq!(
        ends,
        [
            Some(0),
            Some(86_400),
            None,
            None,
            None,
            None,
            None,
            None,
            None
        ]
        .map(|seconds| Ended::Failure("Run.TooManyRequests", seconds))
    );
}
