// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Response that gives no answer".

use crate::ended_run::{Ended, end_time, ended};
use crate::sample_library::{central_loans_request, json_reply};

#[test]
fn body_that_is_no_answer() {
    let bodies = [
        "{".to_owned(),
        r#"{"a":1,"a":2}"#.to_owned(),
        format!("[{}]", vec!["0"; 100_000].join(",")),
    ];

    let ends = bodies.map(|body| {
        let request = central_loans_request().expect("the question is planned");
        ended(&request.finish(Ok(json_reply(body)), end_time()))
    });

    assert_eq!(
        ends,
        [
            Ended::Failure("Run.Unreadable", None),
            Ended::Failure("Run.Unreadable", None),
            Ended::Failure("Run.TooLarge", None),
        ]
    );
}
