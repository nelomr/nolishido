// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What a receipt holds".

use nolishido_engine::{Cost, HttpReply};

use crate::ended_run::{END, ShownReceipt, end_time, shown};
use crate::sample_library::{json_reply, recorded_answer, request_in, sample_pack_with};

#[test]
fn receipt_of_an_answer_and_of_a_failure() {
    let recorded = recorded_answer("copy-status", false).expect("a copy is recorded");
    let pack = sample_pack_with(|_| {}).expect("the sample pack loads");
    let replies = [
        json_reply(recorded.response),
        HttpReply::new(404, vec![]),
        json_reply("{"),
    ];

    let runs = replies.map(|reply| {
        let request = request_in("en", &pack, "copy-status", &[("copy", "QA76.north")])
            .expect("the question is planned");
        request.finish(Ok(reply), end_time())
    });

    let receipt_of = |succeeded| ShownReceipt {
        publisher: "sample-publisher",
        pack: "sample-pack",
        version: 1,
        type_id: "copy-status",
        at: END,
        requests: vec![("api.example.org", "/v1/copies", succeeded, Cost::NoCharge)],
    };
    assert_eq!(
        runs.each_ref().map(|run| shown(&run.receipt)),
        [receipt_of(true), receipt_of(false), receipt_of(false)],
        "of an answer, of a status 404 and of a body that cannot be read"
    );
}

#[test]
fn receipt_of_a_type_whose_value_is_in_the_path() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let pack = sample_pack_with(|_| {}).expect("the sample pack loads");
    let request = request_in(
        "en",
        &pack,
        "branch-loans",
        &[("branch", "main desk"), ("most", "5.00")],
    )
    .expect("the question is planned");

    let run = request.finish(Ok(json_reply(recorded.response)), end_time());

    let paths: Vec<&str> = shown(&run.receipt)
        .requests
        .into_iter()
        .map(|request| request.1)
        .collect();
    assert_eq!(paths, ["/v1/branches/central/loans"]);
}
