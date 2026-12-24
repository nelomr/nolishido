// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Cost says whether a payment went".

use nolishido_engine::{Cost, Run};

use crate::ended_run::{end_time, shown};
use crate::sample_library::{central_loans_request, json_reply, recorded_answer};

/// The cost of each request of the receipt of `run` that gave an answer.
fn costs_of_the_answer(run: &Run) -> Vec<Cost> {
    shown(&run.receipt)
        .requests
        .into_iter()
        .filter(|request| request.2)
        .map(|request| request.3)
        .collect()
}

#[test]
fn same_reply_with_a_payment_and_without() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let [without, with] =
        [(); 2].map(|()| central_loans_request().expect("the question is planned"));
    let reply = || Ok(json_reply(recorded.response.as_str()));

    let runs = [
        without.finish(reply(), end_time()),
        with.finish_paid(reply(), end_time()),
    ];

    assert_eq!(
        runs.each_ref().map(costs_of_the_answer),
        [vec![Cost::NoCharge], vec![Cost::PaymentSent]],
        "the same reply gave an answer to a request with no payment, and then to one with a payment"
    );
}
