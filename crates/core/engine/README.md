# nolishido-engine

[![crates.io](https://img.shields.io/crates/v/nolishido-engine?style=flat-square)](https://crates.io/crates/nolishido-engine)
[![docs.rs](https://img.shields.io/docsrs/nolishido-engine?style=flat-square)](https://docs.rs/nolishido-engine)
[![Licence](https://img.shields.io/crates/l/nolishido-engine?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library with the guard that a text of a person passes before a program reads it. A question typed
in a hurry may carry a private key that was on the clipboard; the guard refuses such a text before anything
interprets, stores or sends it. It does no I/O and builds for native targets and for
`wasm32-unknown-unknown`.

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

## What it does not see

That a text passed does not mean that it is safe, and no program should tell a person so. With no detector
of yours, the guard does not see, among others:

- a password, or a recovery phrase written in words or in groups of digits;
- a key in hexadecimal, base64 or another encoding, with no PEM header;
- a list of bytes with no bracket before it, with another separator such as `;`, with numbers in
  hexadecimal, cut to another count than 32 or 64, or with no closing bracket and words after it;
- a secret broken by a space or a line break;
- the keys and tokens of any particular service.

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
