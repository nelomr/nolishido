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
  It is asked once, and nothing is retried;
- a plan made from other signed bytes than those of the given pack is not sent;
- the rules of the connection are those of `GivenHostClient`, and no setting changes them: no proxy, public
  addresses only, no redirect;
- the body is read only with status 200 and type `application/json`, up to 1 MiB;
- the whole run has 30 seconds, from the lookup of the name to the last byte of the body;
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
- The yes of the person: show the plan, and run it only after that.
- No other way out: send only with the executor, never by other means what `Plan::into_request` gives.
- One question at a time.
- A longer wait after each failure, for who asks on a timer: the thread of a request that ran out of time can last
  minutes.

## What can be lost

The future of `run` owns the receipt. If it is dropped, what was not sent is not sent later, but if the request had
left, its receipt is lost. A panic loses it too, as does the end of the program. So give the run to a task of its own,
do not hide its error, and put no other time limit or `select!` around `run`. Who keeps a history that has to know of
each request writes a note, with an id of its own, before the run, and completes it after.

## When nothing comes

| Outcome          | What it means                                                 | Requests in the receipt |
| ---------------- | ------------------------------------------------------------- | ----------------------- |
| `Run.NotSent`    | It is certain that nothing was sent                           | None                    |
| `Run.Unanswered` | No reply that can be read came, and the request may have left | One, failed             |
| `Run.TooLarge`   | The body is over its limit                                    | One, failed             |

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
