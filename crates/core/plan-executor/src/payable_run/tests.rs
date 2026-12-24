// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What comes back to who may pay, how an unpaid request ends with no payment and with one, and
//! what is told when the answer to a payment is lost. Each request goes over a host that the test
//! writes, but for the one to this computer, which goes over the real client and the lookup of the
//! system.

use std::time::Duration;

use nolishido_engine::{Cost, Plan};
use nolishido_pack::VerifiedPack;

use super::{PaidRun, PayableRun, UnpaidRequest, paid_run_over, payable_run_over};
use crate::written_host::{
    Asked, EndedRun, ListedRequest, WrittenClock, WrittenHost, WrittenReply, central_loans_of,
    on_runtime, planned, recorded_copy, recorded_loans, sample_pack, sample_pack_of_this_computer,
    sample_pack_of_version_2, sample_pack_signed_again,
};
use crate::{PlanExecutor, RequestError};

/// The time at which the runs of these tests end, when a test names no other.
const END: u64 = 1_900_000_000;

/// The text of a `payment-required`.
const TERMS: &str = "dGVybXM=";

/// The payment that is given.
const PAYMENT: &str = "c2lnbmVk";

/// The text of a `payment-response`.
const SETTLEMENT: &str = "c2V0dGxlZA==";

/// The reply of `status`, whose body is empty.
fn reply_of(status: u16) -> WrittenReply {
    WrittenReply {
        status,
        ..WrittenReply::json(Ok(vec![]))
    }
}

/// The host that asks to be paid and says its terms.
fn host_that_asks_to_be_paid() -> WrittenHost {
    WrittenHost::new(Ok(reply_of(402))).saying(Some(TERMS), None)
}

/// The unpaid request of `plan`, which `host` asks to be paid.
async fn unpaid_request(host: &WrittenHost, plan: Plan, pack: &VerifiedPack) -> UnpaidRequest {
    match payable_run_over(host, plan, pack, &WrittenClock::at(END)).await {
        PayableRun::PaymentAsked(unpaid) => unpaid,
        PayableRun::Ended(run) => {
            panic!("the host must ask to be paid, and the run ended: {run:?}")
        }
    }
}

/// The end of the request for the loans at the branch `central`, which `host` asks to be paid and
/// which is sent with [`PAYMENT`] while `in_force` is the pack just loaded.
fn paid_run_with(host: &WrittenHost, in_force: &VerifiedPack) -> PaidRun {
    let pack = sample_pack();
    let clock = WrittenClock::at(END);
    on_runtime(async {
        let unpaid = unpaid_request(host, central_loans_of(&pack), &pack).await;
        paid_run_over(host, unpaid, PAYMENT, in_force, &clock).await
    })
}

/// The payment of each request that `host` got, in order.
fn payments(host: &WrittenHost) -> Vec<Option<String>> {
    host.asked()
        .into_iter()
        .map(|asked| asked.payment)
        .collect()
}

/// A request to `host` for the loans at the branch `central`, as a receipt lists it.
fn listed(host: &str, succeeded: bool, cost: Cost) -> ListedRequest {
    let path = "/v1/branches/central/loans".to_owned();
    (host.to_owned(), path, succeeded, cost)
}

/// The request that was asked to be paid, as a receipt lists it.
fn asked_to_be_paid() -> ListedRequest {
    listed("api.example.org", false, Cost::NoCharge)
}

/// The request that failed with a payment, as a receipt lists it.
fn failed_with_a_payment() -> ListedRequest {
    listed("api.example.org", false, Cost::PaymentSent)
}

#[test]
fn host_that_says_its_terms() {
    let pack = sample_pack();
    let host = host_that_asks_to_be_paid();

    let unpaid = on_runtime(unpaid_request(&host, central_loans_of(&pack), &pack));

    assert_eq!(
        (unpaid.payment_required(), unpaid.address()),
        (TERMS, "https://api.example.org/v1/branches/central/loans"),
        "the terms, and the address that was asked"
    );
    assert_eq!(
        (payments(&host), host.body_limits()),
        (vec![None], vec![]),
        "the payment of each request, and the limit of each body asked for"
    );
}

#[test]
fn replies_that_ask_for_no_payment() {
    let loans = recorded_loans();
    let cases = [
        (
            "402 with no terms",
            WrittenHost::new(Ok(reply_of(402))),
            Err(("Run.PaymentAsked", None)),
        ),
        (
            "an answer with terms",
            WrittenHost::new(Ok(WrittenReply::json(Ok(loans.response)))).saying(Some(TERMS), None),
            Ok(loans.lines),
        ),
        (
            "503 with terms",
            WrittenHost::new(Ok(reply_of(503))).saying(Some(TERMS), None),
            Err(("Run.Status", Some(503))),
        ),
        (
            "no connection",
            WrittenHost::new(Err(RequestError::NotConnected)),
            Err(("Run.NotSent", None)),
        ),
    ];

    for (case, host, outcome) in cases {
        let pack = sample_pack();
        let clock = WrittenClock::at(END);

        let run = on_runtime(payable_run_over(
            &host,
            central_loans_of(&pack),
            &pack,
            &clock,
        ));

        let ended = match run {
            PayableRun::Ended(run) => Some(EndedRun::of(&run).outcome),
            PayableRun::PaymentAsked(_) => None,
        };
        assert_eq!(ended, Some(outcome), "how the run ends, with {case}");
    }
}

/// Who does not pay gets the same run, which is ended in the same way.
#[test]
fn unpaid_request_that_gets_no_payment() {
    let pack = sample_pack();
    let clock = WrittenClock::at(END);
    let hosts = [(); 2].map(|()| host_that_asks_to_be_paid());

    let unpaid = on_runtime(unpaid_request(&hosts[0], central_loans_of(&pack), &pack));
    clock.set(1_900_000_005);
    let runs = [
        EndedRun::of(&unpaid.into_run(&clock)),
        hosts[1].ended_run(central_loans_of(&pack), &pack, &clock),
    ];

    let ended = || EndedRun {
        outcome: Err(("Run.PaymentAsked", None)),
        version: 1,
        at: 1_900_000_005,
        requests: vec![asked_to_be_paid()],
    };
    assert_eq!(
        runs,
        [ended(), ended()],
        "the end of an unpaid request, and the run of who does not pay"
    );
    assert_eq!(
        hosts.each_ref().map(payments),
        [vec![None], vec![None]],
        "the payment of each request that each host got"
    );
}

#[test]
fn paid_question_gets_its_answer() {
    let pack = sample_pack();
    let plan = planned(&pack, "copy-status", &[("copy", "QA76.north")]);
    let clock = WrittenClock::at(END);
    let copy = recorded_copy();
    let host = host_that_asks_to_be_paid()
        .then(Ok(WrittenReply::json(Ok(copy.response))))
        .setting(&clock, 1_900_000_007);

    let paid = on_runtime(async {
        let unpaid = unpaid_request(&host, plan, &pack).await;
        paid_run_over(&host, unpaid, PAYMENT, &pack, &clock).await
    });

    let asked_with = |payment: Option<&str>| Asked {
        host: "api.example.org".to_owned(),
        path: "/v1/copies?code=QA76&shelf=north".to_owned(),
        payment: payment.map(str::to_owned),
        time_limit: Duration::from_secs(30),
    };
    assert_eq!(
        host.asked(),
        [asked_with(None), asked_with(Some(PAYMENT))],
        "the host must be asked twice for the same, and only then with the payment"
    );
    let listed = |succeeded, cost| {
        let (host, path) = ("api.example.org".to_owned(), "/v1/copies".to_owned());
        (host, path, succeeded, cost)
    };
    assert_eq!(
        EndedRun::of(&paid.run),
        EndedRun {
            outcome: Ok(copy.lines),
            version: 1,
            at: 1_900_000_007,
            requests: vec![
                listed(false, Cost::NoCharge),
                listed(true, Cost::PaymentSent)
            ],
        },
        "the run, which ends once the body was asked for"
    );
}

#[test]
fn pack_replaced_while_the_payment_was_decided() {
    let packs_in_force = [
        ("signed again", sample_pack_signed_again()),
        ("version 2", sample_pack_of_version_2()),
    ];

    for (case, in_force) in packs_in_force {
        let host =
            host_that_asks_to_be_paid().then(Ok(WrittenReply::json(Ok(recorded_loans().response))));

        let run = EndedRun::of(&paid_run_with(&host, &in_force).run);

        assert_eq!(
            (payments(&host), run.outcome, run.requests),
            (
                vec![None],
                Err(("Run.NotSent", None)),
                vec![asked_to_be_paid()]
            ),
            "the payment of each request, the outcome and the receipt, with the pack {case}"
        );
    }
}

#[test]
fn payment_that_certainly_did_not_leave() {
    let failures = [
        RequestError::HeaderRefused,
        RequestError::HostNotPublic,
        RequestError::NotConnected,
    ];

    for failure in failures {
        let host = host_that_asks_to_be_paid().then(Err(failure));

        let run = EndedRun::of(&paid_run_with(&host, &sample_pack()).run);

        assert_eq!(
            (run.outcome, run.requests),
            (Err(("Run.NotSent", None)), vec![asked_to_be_paid()]),
            "the outcome and the receipt, when the host then fails with {failure:?}"
        );
    }
}

#[test]
fn paid_request_to_this_computer() {
    let pack = sample_pack_of_this_computer();
    let host = host_that_asks_to_be_paid();

    let paid = on_runtime(async {
        let unpaid = unpaid_request(&host, central_loans_of(&pack), &pack).await;
        let executor = PlanExecutor::new().expect("an executor");
        let clock = WrittenClock::at(END);
        executor
            .run_with_payment(unpaid, PAYMENT, &pack, &clock)
            .await
    });

    let run = EndedRun::of(&paid.run);
    assert_eq!(
        (run.outcome, run.requests),
        (
            Err(("Run.NotSent", None)),
            vec![listed("api.localhost", false, Cost::NoCharge)]
        ),
        "the outcome, and the receipt with only the request that was asked to be paid"
    );
}

#[test]
fn answer_that_was_lost() {
    let host = host_that_asks_to_be_paid().then(Err(RequestError::NoReply));

    let paid = paid_run_with(&host, &sample_pack());

    let run = EndedRun::of(&paid.run);
    assert_eq!(
        (run.outcome, paid.payment_response, run.requests),
        (
            Err(("Run.Unanswered", None)),
            None,
            vec![asked_to_be_paid(), failed_with_a_payment()]
        ),
        "the outcome, the settlement and the receipt"
    );
    assert_eq!(
        payments(&host),
        [None, Some(PAYMENT.to_owned())],
        "the host must get the payment once"
    );
}

#[test]
fn settlement_is_known_and_the_body_is_not() {
    let cases = [
        (RequestError::NoReply, "Run.Unanswered"),
        (RequestError::BodyTooLong, "Run.TooLarge"),
    ];

    for (failure, code) in cases {
        let host = host_that_asks_to_be_paid()
            .then(Ok(WrittenReply::json(Err(failure))))
            .saying(None, Some(SETTLEMENT));

        let paid = paid_run_with(&host, &sample_pack());

        assert_eq!(
            (
                EndedRun::of(&paid.run).outcome,
                paid.payment_response.as_deref()
            ),
            (Err((code, None)), Some(SETTLEMENT)),
            "the outcome and the settlement, when the body fails with {failure:?}"
        );
    }
}

#[test]
fn payment_that_the_host_does_not_take() {
    let refusal = Some("cmVmdXNlZA==");
    let cases = [
        (402, Some("b3RoZXI="), None, ("Run.PaymentAsked", None)),
        (402, None, refusal, ("Run.PaymentAsked", None)),
        (503, None, None, ("Run.Status", Some(503))),
    ];

    for (status, terms, settlement, failure) in cases {
        let host = host_that_asks_to_be_paid()
            .then(Ok(reply_of(status)))
            .saying(terms, settlement);

        let paid = paid_run_with(&host, &sample_pack());

        let run = EndedRun::of(&paid.run);
        assert_eq!(
            (run.outcome, paid.payment_response.as_deref(), run.requests),
            (
                Err(failure),
                settlement,
                vec![asked_to_be_paid(), failed_with_a_payment()]
            ),
            "the outcome, settlement and receipt, with {status}, {terms:?} and {settlement:?}"
        );
        assert_eq!(
            payments(&host),
            [None, Some(PAYMENT.to_owned())],
            "the host must get the payment once, with {status}, {terms:?} and {settlement:?}"
        );
    }
}

#[test]
fn paid_run_printed_for_a_developer() {
    let pack = sample_pack();
    let unpaid = on_runtime(unpaid_request(
        &host_that_asks_to_be_paid(),
        central_loans_of(&pack),
        &pack,
    ));
    let host = host_that_asks_to_be_paid()
        .then(Ok(WrittenReply::json(Ok(recorded_loans().response))))
        .saying(None, Some(SETTLEMENT));
    let paid = paid_run_with(&host, &pack);

    assert_eq!(
        format!("{:?}", PayableRun::PaymentAsked(unpaid)),
        "PaymentAsked(UnpaidRequest { .. })"
    );
    let printed = format!("{paid:?}");
    let outcome = format!("{:?}", paid.run.outcome);
    assert!(
        printed.starts_with("PaidRun") && printed.contains(&outcome),
        "the paid run must say its type and {outcome}: {printed}"
    );
    let told: Vec<&str> = [TERMS, PAYMENT, SETTLEMENT, "loans"]
        .into_iter()
        .filter(|text| printed.contains(text))
        .collect();
    assert!(told.is_empty(), "the paid run tells {told:?}: {printed}");
}
