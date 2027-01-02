# nolishido-engine

[![crates.io](https://img.shields.io/crates/v/nolishido-engine?style=flat-square)](https://crates.io/crates/nolishido-engine)
[![docs.rs](https://img.shields.io/docsrs/nolishido-engine?style=flat-square)](https://docs.rs/nolishido-engine)
[![Licence](https://img.shields.io/crates/l/nolishido-engine?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library with two parts: the guard that a text of a person passes before a program reads it, and the
plan of a question, which a person sees before anything is sent and which ends in an answer and a receipt. A question typed in a hurry may carry a private
key that was on the clipboard; the guard refuses such a text before anything interprets, stores or sends it. The
library does no I/O and builds for native targets and for `wasm32-unknown-unknown`.

## Overview

- **`InputGuard`** judges a text. It refuses one of over 2,000 characters, and one that holds a private key
  written as a list of 32 or 64 bytes, as the usual languages and tools print one, or in PEM form or that of
  PGP, which its opening line tells even when it is cut after the words `PRIVATE KEY`. The text is searched
  as it was written and also without its control characters and others that show nothing. It also refuses
  a text with a character that turns its direction (`Bidi_Control` of Unicode), since a person may see
  `21` where a program reads `12`. Text copied from a page may carry one that nobody sees: ask the person
  to type it again.
- **`SecretDetector`** adds a search of your own: a function with the id of the module it comes from.
- **`AdmittedText`** is the text that passed, unchanged. Only a guard makes one, so a function that takes it
  cannot be given a text that nobody judged.
- **`TextRefusal`** says why a text was refused, and holds nothing of it.
- **`Engine`** holds the guard and the value checks of a build. `Engine::plan` makes the `Plan` of a question type of
  a pack, loaded with [`nolishido-pack`](https://crates.io/crates/nolishido-pack), for the values given.
- **`ValueCheck`** says whether a text is a genuine value of an input kind, such as a code with the right check digit.
  It is a function with the id of its module, asked only about the packs that require that module.
- **`Plan`** shows all that will be sent, and gives one `PlannedRequest`: a `GET` with no body. Neither can be copied.
  `Plan::is_from` says whether a loaded pack is the one that it was made from, by its signed bytes. After an update, or
  when the pack was signed again, plan the question again with `Plan::given`. `PlannedRequest::is_from` says the same of
  the request taken out of a plan, for whoever keeps it for a while.
- **`PlanRefusal`** says why there is no plan. It has a stable code and the name of the input, and holds nothing of a
  value.
- **`PlannedRequest::finish`** takes the `HttpReply`, or why there is none, and the time, and gives the `Run`: an
  `Outcome`, which is an answer or a `Failure`, and a `Receipt` of what was asked and whether a payment went. Only a
  reply of status 200 and type `application/json`, of up to 1 MiB, is read, and no text of an error is given.
- **`PlannedRequest::finish_paid`** is for a request that was sent once with no payment, was asked to be paid, and was
  sent once more with one. Its receipt lists both sendings, or only the first when the outcome is `Run.NotSent`: the
  payment never left.
- **`Cost`** of a sending is `NoCharge`, or `PaymentSent`: a payment left with it, or may have. `Plan::cost` is always
  `NoCharge`, so a yes to a plan is no yes to a payment. The crate takes no payment and checks none against the terms of
  a host: who sends one keeps it out of every log and writes a note before sending it.
- **`HttpReply::needs_body`** says, from the status and the type, whether the body is read, so a program can skip any
  other. `HttpReply::with_body` adds it later. A body over the limit need not be kept: end the run with
  `NoReply::BodyTooLong`.
- **`Answered::detail`** gives what follows the lines of an answer in a mode: nothing, each value with its name, or the
  whole response as text.

## Install

```sh
cargo add nolishido-engine
```

To plan a question, add [`nolishido-pack`](https://crates.io/crates/nolishido-pack) in the same version.

## Use

```rust
use nolishido_engine::{AdmittedText, InputGuard, SecretDetector};

fn answer(question: &AdmittedText<'_>) {
    println!("reading {} bytes", question.as_str().len());
}

let guard = InputGuard::new(vec![SecretDetector::new("library-card", |text| {
    text.contains("card-pin-")
})]);

match guard.admit("Where is \"Dune\"?") {
    Ok(question) => answer(&question),
    Err(refusal) => println!("{refusal}"),
}
```

### From a question to a receipt

The crate sends nothing: `get` asks the address with a `GET` and follows no redirect. In an app, send the request with
[`nolishido-plan-executor`](https://crates.io/crates/nolishido-plan-executor).

```rust
use std::collections::BTreeMap;
use std::sync::Arc;

use nolishido_engine::{
    Engine, HttpReply, NoReply, Outcome, PlanRefusal, PlanRequest, Receipt, Timestamp,
};
use nolishido_pack::{AnswerLine, VerifiedPack};

/// Asks for the loans at a branch of a library, if the person agrees to what will be sent.
fn ask(
    engine: &Engine,
    pack: &Arc<VerifiedPack>,
    agrees: impl Fn(&str) -> bool,
    get: impl Fn(&str) -> Result<HttpReply, NoReply>,
    now: impl Fn() -> Timestamp,
) -> Result<Option<Receipt>, PlanRefusal> {
    let values = BTreeMap::from([("branch".to_owned(), "Main Desk".to_owned())]);
    let plan = engine.plan(pack, &PlanRequest::new("branch-loans", "en", &values))?;
    for input in plan.inputs() {
        match &input.unit {
            Some(unit) => println!("{}: {} {unit}", input.description, input.given),
            None => println!("{}: {}", input.description, input.given),
        }
    }
    for input in plan.left_out() {
        println!("{}: {}", input.description, input.effect.as_deref().unwrap_or("not said"));
    }
    if !agrees(plan.address()) {
        return Ok(None);
    }

    let request = plan.into_request();
    let reply = get(request.address());
    let run = request.finish(reply, now());
    match &run.outcome {
        Outcome::Answered(answered) => {
            for line in &answered.answer().lines {
                if let AnswerLine::Text { text, .. } = line {
                    println!("{text}");
                }
            }
        }
        Outcome::Failed(failure) => println!("{}", failure.code()),
        _ => {}
    }
    Ok(Some(run.receipt))
}
```

Load the pack with the modules that `Engine::modules` gives, so that it says what the build has. The engine compares
them again: with a module missing there is no plan.

A value is refused, in this order, when the guard refuses it, when it holds a character that is not seen, when the
catalog does not take it, when it is an amount of something that was not given, and when a check denies it.

## What it does not see

That a text passed does not mean that it is safe, and no program should tell a person so. With no detector
of yours, the guard does not see, among others:

- a password, or a recovery phrase written in words or in groups of digits;
- a key in hexadecimal, base64 or another encoding, with no PEM header;
- a list of bytes with no bracket before it, with another separator such as `;`, with numbers in
  hexadecimal, cut to another count than 32 or 64, or with no closing bracket and words after it;
- a secret broken by a space or a line break;
- the keys and tokens of any particular service.

A plan has limits too:

- a value check can tell a mistyped code, not whether what it names exists;
- a letter that looks like another one is seen only in the address, where it is encoded, unless a check refuses it;
- a value with letters that go from right to left has to be isolated by the screen that shows it;
- what is asked in place of an input that was left out is the word of the publisher of the pack;
- the unit of an amount is the word of the publisher too, and nothing checks it. Whoever draws an amount draws its
  `PlannedInput::unit` beside it: without it, the number reads as whole units.

A run and its receipt have others:

- nothing here proves that a reply came from the host that was asked: whoever sends the request has to be sure of it;
- the cost `PaymentSent` does not say that the payment was taken, nor how much it was;
- a receipt is a note for its owner and no proof for others. A value that was sent in the path is in it, and two runs
  of a question type in the same second can give equal ones;
- `Answer` and `AnswerLine` print their lines with `Debug`, so do not write them in a log. The types of this crate do
  not print them.

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

The guard does not wipe memory. The text stays with its caller, and the copy that the guard searches is
freed, not zeroized.

What this crate protects against, and what stays open:
[threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md).

How this crate is checked is in [testing.md](https://github.com/nelomr/nolishido/blob/main/docs/testing.md).

To report a vulnerability, follow
[SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
