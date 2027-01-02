# nolishido-pack

[![crates.io](https://img.shields.io/crates/v/nolishido-pack?style=flat-square)](https://crates.io/crates/nolishido-pack)
[![docs.rs](https://img.shields.io/docsrs/nolishido-pack?style=flat-square)](https://docs.rs/nolishido-pack)
[![Licence](https://img.shields.io/crates/l/nolishido-pack?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library for VerticalPacks, the signed data a vertical ships: it verifies a pack before an app
installs or loads it, reads its catalog of question types, and builds the request and the answer of a type.
Signatures are verified with [`nolishido-trust`](https://crates.io/crates/nolishido-trust). It does no
network access and builds for native targets and for `wasm32-unknown-unknown`.

## Install

```sh
cargo add nolishido-pack
```

`install` and `verify_pack` take types of [`nolishido-trust`](https://crates.io/crates/nolishido-trust): add it in the
same version.

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-pack).

- **Install and load.** `install` judges a pack against a trust root, its publishers list and its registry
  index. `verify_pack` loads an installed one against what was recorded and the modules built into the app:
  a pack that requires another one is refused. `VerifiedPack::is_same_as` says whether two loaded packs came from
  the same signed bytes; the same content signed again is another pack.
- **Validate.** `validate_pack` checks a signed envelope against the public keys of its publisher, with no
  registry, for the tool that authors a pack.
- **Catalog.** `parse_catalog` reads a catalog of `catalog_schema` 1, 2 or 3 and checks it; a loaded pack gives
  its own. A checked catalog gives its languages, scopes, topics, profiles and question types, with their
  texts. `Catalog::help` and `Catalog::unit` give those of schema 3.
- **Request and answer.** `build_request` gives the path and query of the one request of a question type for
  the values given, with no host, and sends nothing; `render_answer` gives the lines of its answer from the
  response, each with its pieces; `readable_response` gives the whole response as text for people.

The formats are described in
[pack.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/pack.md) and
[catalog-format.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/catalog-format.md).

## Read a loaded pack

A loaded pack gives its name, its legal text, the modules it requires and its catalog. Ask the catalog which
of its languages to read in, then read every text in that one: a language spelled in another way gives nothing.
This lists what the pack of a library says, under the topics of its catalog:

```rust
use nolishido_pack::VerifiedPack;

fn show(pack: &VerifiedPack, asked: &str) {
    let catalog = pack.catalog();
    // `EN` gives `en`; a language that the catalog lacks gives its first one.
    let language = catalog.language(asked);
    println!("{}", pack.name(language).unwrap_or_default());
    println!("{}", pack.legal_text(language).unwrap_or_default());
    for module in pack.required_modules() {
        println!("requires {}", module.as_str());
    }
    for topic in catalog.topics() {
        println!("{}", topic.title(language).unwrap_or_default());
        for question_type in catalog.question_types().filter(|one| one.topic() == topic.id()) {
            // Such as "Loans of a reader at a branch".
            println!("  {}", question_type.title(language).unwrap_or_default());
            for input in question_type.inputs() {
                println!(
                    "    {}: {}",
                    input.description(language).unwrap_or_default(),
                    catalog.hint(input, language).unwrap_or_default(),
                );
                // The name that people use for what would be sent, such as `Main Desk` for `central`.
                if let Some(name) = catalog.name_of(input, "central") {
                    println!("    central is {name}");
                }
            }
        }
    }
}
```

## Help and units

A catalog of schema 3 can have two more members; see
[help and units](https://github.com/nelomr/nolishido/blob/main/docs/architecture/catalog-format.md#help-and-units)
for the rules and an example.

| Member  | Is                                                             | Read it with                              |
| ------- | -------------------------------------------------------------- | ----------------------------------------- |
| `help`  | A short text about a value, opened only when a person needs it | `Catalog::help(input, language)`          |
| `units` | The names of the unit of an amount, by what it counts          | `Catalog::unit(input, counted, language)` |

Each gives nothing when the publisher wrote none. `counted` is the text that is sent for what the amount
counts, not a name that stands for it. No number is converted. In a plan of
[`nolishido-engine`](https://crates.io/crates/nolishido-engine), `PlannedInput::unit` has the unit already.

## Show an answer

A line of an answer may hold text received in the response. Its pieces, joined, are its text, and they say who
wrote each part: the words are the pack's, and a value counts as received whole. So an app can mark what was
received, and never pass it on as its own words:

```rust
use nolishido_pack::{Answer, AnswerLine, LinePiece, ValueForm};

fn show(answer: &Answer) {
    for line in &answer.lines {
        match line {
            AnswerLine::Text { pieces, .. } => pieces.iter().for_each(show_piece),
            AnswerLine::RowsLeftOut { shown, total, .. } => println!("{shown} of {total} rows"),
            _ => {}
        }
    }
}

fn show_piece(piece: &LinePiece) {
    match piece {
        LinePiece::Words { text, .. } => println!("words: {text}"),
        LinePiece::Value { form: ValueForm::Missing, text, .. } => println!("not received: {text}"),
        // Such as "Day to return it", 2030-02-01, read at `loans[].due`.
        LinePiece::Value { label, path, text, .. } => {
            println!("received: {} = {text}", label.as_ref().unwrap_or(path));
        }
        _ => {}
    }
}
```

`readable_response` gives all that was received, with a member or an item in each line. Line breaks and invisible
characters are escaped, so nothing received can pass for another member, and the text reads back as the same
values:

```rust
let text = nolishido_pack::readable_response(br#"{"title":"Dune","due":null,"copies":[2]}"#)?;
assert_eq!(
    text,
    r#"{
  "copies": [
    2
  ],
  "due": null,
  "title": "Dune"
}"#
);
# Ok::<(), nolishido_pack::PreviewError>(())
```

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- A pack is refused when its signatures, its record or any of its rules do not hold; unknown members are
  refused, except inside `theme`, `companion`, `blocks`, `entity_kinds` and `onboarding`, where any object is
  accepted and the crate reads nothing.
- The crate sends no request, and `build_request` only checks that the values fit the catalog. To send one, make
  a plan with `Engine::plan` of [`nolishido-engine`](https://crates.io/crates/nolishido-engine), which also
  searches the values for secrets and shows a person what will be sent.
- Send the request of the plan with [`nolishido-plan-executor`](https://crates.io/crates/nolishido-plan-executor). An
  app that has no way to use it sends the request as a `GET` over HTTPS, only to the host of the pack, never to a private
  address, and follows no redirect to another host.
- What this crate protects against, what stays open, and the
  [duties](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md#duties) of the app that uses it:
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
