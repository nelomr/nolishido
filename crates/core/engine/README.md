# nolishido-engine

[![crates.io](https://img.shields.io/crates/v/nolishido-engine?style=flat-square)](https://crates.io/crates/nolishido-engine)
[![docs.rs](https://img.shields.io/docsrs/nolishido-engine?style=flat-square)](https://docs.rs/nolishido-engine)
[![Licence](https://img.shields.io/crates/l/nolishido-engine?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library with two parts: the guard that a text of a person passes before a program reads it, and the
plan of a question, which a person sees before anything is sent. A question typed in a hurry may carry a private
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
- **`PlanRefusal`** says why there is no plan. It has a stable code and the name of the input, and holds nothing of a
  value.

## Install

```sh
cargo add nolishido-engine
```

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

### Plan a question

```rust
use std::collections::BTreeMap;
use std::sync::Arc;

use nolishido_engine::{Engine, PlanRefusal, PlanRequest, PlannedRequest};
use nolishido_pack::VerifiedPack;

/// Shows the plan of a question about a branch of a library; its request is sent only if the person agrees.
fn planned(
    engine: &Engine,
    pack: &Arc<VerifiedPack>,
    agrees: impl Fn(&str) -> bool,
) -> Result<Option<PlannedRequest>, PlanRefusal> {
    let values = BTreeMap::from([("branch".to_owned(), "Main Desk".to_owned())]);
    let plan = engine.plan(pack, &PlanRequest::new("branch-loans", "en", &values))?;
    for input in plan.inputs() {
        println!("{}: {}", input.description, input.given);
    }
    for input in plan.left_out() {
        println!("{}: {}", input.description, input.effect.as_deref().unwrap_or("not said"));
    }
    Ok(agrees(plan.address()).then(|| plan.into_request()))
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
- what is asked in place of an input that was left out is the word of the publisher of the pack.

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

The guard does not wipe memory. The text stays with its caller, and the copy that the guard searches is
freed, not zeroized.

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
