# nolishido-plan-executor

[![crates.io](https://img.shields.io/crates/v/nolishido-plan-executor?style=flat-square)](https://crates.io/crates/nolishido-plan-executor)
[![docs.rs](https://img.shields.io/docsrs/nolishido-plan-executor?style=flat-square)](https://docs.rs/nolishido-plan-executor)
[![Licence](https://img.shields.io/crates/l/nolishido-plan-executor?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that sends the request of a plan, made with
[`nolishido-engine`](https://crates.io/crates/nolishido-engine), to the host of its pack over
[`nolishido-https-client`](https://crates.io/crates/nolishido-https-client), and ends its run. It builds for native
targets only.

## Install

```sh
cargo add nolishido-plan-executor
```

It needs a tokio runtime and a rustls provider, and `nolishido-engine`, `nolishido-pack` and `nolishido-trust` of the
same version; see what the caller gives, below.

## One plan, one run

`PlanExecutor::run` takes the plan by value, with the pack that was just loaded and a clock, and gives one `Run`:

- the request is a `GET` to the host of the pack, with the path and the query of the address that the plan showed.
  `run` asks it once, and nothing is retried. It is asked once more only with a payment, as
  [below](#when-the-host-asks-to-be-paid);
- a plan made from other signed bytes than those of the given pack is not sent;
- the rules of the connection are those of `GivenHostClient`, and no setting changes them: no proxy, public
  addresses only, no redirect;
- the body is read only with status 200 and type `application/json`, up to 1 MiB;
- each sending has 30 seconds, from the lookup of the name to the last byte of the body;
- the clock is read when the run ends.

## Use

Give the run to a task of its own and wait for it. The task owns all that it needs, so any thread of the runtime may
go on with it. Do not hide the error of the task.

```rust,no_run
use std::sync::Arc;

use nolishido_engine::{Plan, Run};
use nolishido_pack::VerifiedPack;
use nolishido_plan_executor::PlanExecutor;
use nolishido_trust::Clock;
use tokio::task::JoinError;

/// Runs a plan that the person has agreed to. `pack` was loaded right before this call.
async fn run_in_a_task(
    executor: Arc<PlanExecutor>,
    plan: Plan,
    pack: Arc<VerifiedPack>,
    clock: Arc<dyn Clock + Send + Sync>,
) -> Result<Run, JoinError> {
    let task = tokio::spawn(async move { executor.run(plan, &pack, clock.as_ref()).await });
    task.await
}
```

The task goes on when whoever waits for it is dropped, but then nobody gets its run. A receipt that has to be kept
even then is kept from inside the task.

## When the host asks to be paid

`PlanExecutor::run_payable` runs a plan as `run` does, with one difference: when the host answers 402 with a
`payment-required` header, the run does not end and an `UnpaidRequest` comes back. It has the address that was asked and
the text of that header, unchanged and not read. Nothing here pays, chooses or signs.

- `run_with_payment` sends the same request once more, with your payment in its `payment-signature` header, and gives a
  `PaidRun`: the run, and the text of `payment-response` when the head of the reply had it, unchanged and not read.
- `UnpaidRequest::into_run` ends it with no payment, as `Run.PaymentAsked`. To drop it sends nothing, and loses the
  receipt of the request that left.
- Either one uses it up, so one unpaid request cannot be paid twice. The same question can be planned and paid again:
  only you can stop that.

**The crate does not check that a payment fits its terms.** Read the terms and compare them with the address before you
sign. A payment is not for a log: whoever has it may be able to spend it.

```rust,no_run
use std::sync::Arc;

use nolishido_engine::{Plan, Run};
use nolishido_pack::VerifiedPack;
use nolishido_plan_executor::{PayableRun, PlanExecutor};
use nolishido_trust::Clock;
use tokio::task::JoinError;

/// Runs a plan that the person has agreed to, and pays when `pay` gives a payment for an address and its terms.
/// `pay` decides, and signs only what fits the terms. `load` loads the pack of the plan again, and `note` keeps
/// the payment before it is sent.
async fn run_and_pay_in_tasks(
    executor: Arc<PlanExecutor>,
    plan: Plan,
    pack: Arc<VerifiedPack>,
    pay: impl Fn(&str, &str) -> Option<String>,
    load: impl Fn() -> Option<Arc<VerifiedPack>>,
    note: impl Fn(&str),
    clock: Arc<dyn Clock + Send + Sync>,
) -> Result<Option<Run>, JoinError> {
    let first = tokio::spawn({
        let (executor, clock) = (Arc::clone(&executor), Arc::clone(&clock));
        async move { executor.run_payable(plan, &pack, clock.as_ref()).await }
    });
    let unpaid = match first.await? {
        PayableRun::Ended(run) => return Ok(Some(run)),
        PayableRun::PaymentAsked(unpaid) => unpaid,
        _ => return Ok(None),
    };

    // No task runs while the payment is decided.
    let payment = pay(unpaid.address(), unpaid.payment_required());
    let (Some(payment), Some(pack)) = (payment, load()) else {
        return Ok(Some(unpaid.into_run(clock.as_ref())));
    };

    note(&payment);
    let second = tokio::spawn(async move {
        executor.run_with_payment(unpaid, &payment, &pack, clock.as_ref()).await
    });
    let paid = second.await?;
    // `paid.payment_response` is what the host says of the settlement. It proves nothing.
    Ok(Some(paid.run))
}
```

The pack is loaded again because time can pass between the two requests: a pack of other signed bytes than those of the
plan sends nothing. So does a payment that is not 1 to 8,190 characters of base64. The payment is taken by loan, so you
still have it after the call. If the host asks for a payment again, its new terms are not given.

| Outcome of `run_with_payment`                             | What is certain                            |
| --------------------------------------------------------- | ------------------------------------------ |
| `Run.NotSent`                                             | The payment did not leave this computer    |
| `Run.Unanswered`, `Run.TooLarge`                          | It left, or may have                       |
| `Run.PaymentAsked`, `Run.Status`, `Run.TooManyRequests`   | It left. Whether it was taken is not known |
| An answer, `Run.NotJson`, `Run.Unreadable`                | It left, and the host answered 200         |
| The future was dropped, a panic or the end of the program | Nothing                                    |

Only after `Run.NotSent` did the payment certainly stay here. After any other outcome never sign another at once: the
money may have moved. A settlement, when there is one, is the word of the host. Nothing is sent again by itself.

## What the caller gives

- A provider of `rustls` 0.23 (another version of `rustls` does not count), installed once as the default of the process
  before `PlanExecutor::new`. With none, `new` fails with `RequestError::TlsUnavailable`.
- A `tokio` 1 runtime (features `rt` and `time`) with its timer on, which lives until the run ends. A thread has to run
  it: use `Runtime::block_on` or a runtime with several threads (feature `rt-multi-thread`). With `Handle::block_on` on
  a current-thread runtime that no thread runs, the limits of time may not hold.
- A log with no `debug` or `trace` records of `reqwest`, `hyper_util` and `rustls`, in a debug build too: they can hold
  the host and its addresses. And with `rustls_platform_verifier`, a target of its own, off, in a release too: at
  `error` it writes the text of the system on a certificate, which can hold a name that the server chose.
- The pack, loaded right before `run`, and never one kept beside the plan. If it does not load, drop the plan.
- The yes of the person: show the plan, and run it only after that. A yes to a plan is no yes to a payment.
- With a payment: the check that it fits the terms, the pack loaded again, a note before `run_with_payment`, and no
  payment in any log.
- No other way out: send only with the executor, never by other means what `Plan::into_request` gives, nor a payment.
- One question at a time.
- A longer wait after each failure, for who asks on a timer: the thread of a request that ran out of time can last
  minutes.

## What can be lost

The future of `run` owns the receipt. If it is dropped, what was not sent is not sent later, but if the request had
left, its receipt is lost. A panic loses it too, as does the end of the program. So give the run to a task of its own,
do not hide its error, and put no other time limit or `select!` around `run`. Who keeps a history that has to know of
each request writes a note, with an id of its own, before the run, and completes it after.

The same holds for `run_payable` and `run_with_payment`. Before `run_with_payment`, write a note with the payment or how
to find it: if its future is dropped after the request left, or the program ends, nothing else says that it was sent.

## When nothing comes

| Outcome          | What it means                                                 | Requests in the receipt | With `run_with_payment`   |
| ---------------- | ------------------------------------------------------------- | ----------------------- | ------------------------- |
| `Run.NotSent`    | It is certain that nothing was sent                           | None                    | One: the one asked to pay |
| `Run.Unanswered` | No reply that can be read came, and the request may have left | One, failed             | Two, failed               |
| `Run.TooLarge`   | The body is over its limit                                    | One, failed             | Two, failed               |

With `run_with_payment`, these rows speak of the second sending: the first one left and had its reply.

Neither the outcome nor the receipt holds the text of a failure. Where a proxy is the only way out, each run ends as
`Run.NotSent`, since no proxy is used.

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- What this crate protects against, and what stays open:
  [threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md).
- How this crate is checked is in
  [testing.md](https://github.com/nelomr/nolishido/blob/main/docs/testing.md).
- To report a vulnerability, follow
  [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
