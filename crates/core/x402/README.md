# nolishido-x402

[![crates.io](https://img.shields.io/crates/v/nolishido-x402?style=flat-square)](https://crates.io/crates/nolishido-x402)
[![docs.rs](https://img.shields.io/docsrs/nolishido-x402?style=flat-square)](https://docs.rs/nolishido-x402)
[![Licence](https://img.shields.io/crates/l/nolishido-x402?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that reads what a 402 asks and what a settlement says, by
[x402 version 2](https://github.com/x402-foundation/x402/blob/main/specs/x402-specification-v2.md), and writes the message
of a payment that somebody else signed. Nothing here pays: it does no I/O, holds no key, chooses no way to pay and signs
nothing. It reads and writes no other version of the protocol, and only the messages that HTTP headers carry.

## Install

```sh
cargo add nolishido-x402
```

The example below also uses [`base64`](https://crates.io/crates/base64) 0.23.

## What it does

- `parse_payment_required` reads the value of a `payment-required` header: the address of the resource and the ways to
  pay for it.
- `write_payment_signature` writes the value of a `payment-signature` header: the resource, the way to pay and any
  extensions with the characters received, and the signed payload that you give.
- `parse_settlement_response` reads the value of a `payment-response` header: success, transaction, network and the code
  of the reason.

The full reference is on [docs.rs](https://docs.rs/nolishido-x402). To send a request and take these headers from its
reply, use an HTTP client of your own, or [`nolishido-https-client`](https://crates.io/crates/nolishido-https-client).

## Use

```rust
use std::error::Error;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use nolishido_x402::{parse_payment_required, write_payment_signature};

fn main() -> Result<(), Box<dyn Error>> {
    // The value of the `payment-required` header of a 402, made here as a server makes it.
    let header = STANDARD.encode(
        r#"{
            "x402Version": 2,
            "resource": { "url": "https://api.example.org/v1/books" },
            "accepts": [{
                "scheme": "exact",
                "network": "example:1",
                "amount": "10000",
                "asset": "asset-one",
                "payTo": "library-one",
                "maxTimeoutSeconds": 60
            }]
        }"#,
    );

    let required = parse_payment_required(&header)?;
    // Take the entry from `required` itself: an equal one of another challenge is refused.
    let accepted = required.accepts().first().ok_or("no way to pay that keeps the rules")?;
    assert_eq!(accepted.amount().as_str(), "10000");

    // What the scheme of the entry asks for, signed by somebody else.
    let payload = r#"{"signature":"signed-by-another"}"#;
    // `payment.as_str()` is the value of the `payment-signature` header.
    let payment = write_payment_signature(&required, accepted, payload)?;

    let message = String::from_utf8(STANDARD.decode(payment.as_str())?)?;
    assert!(message.ends_with(r#""payload":{"signature":"signed-by-another"}}"#));
    Ok(())
}
```

Before anything is signed or sent, write the message once with a payload as long as the real one: a challenge that can be
read can still be too long to be paid.

## What the values mean

- An amount is an exact text, and has no unit without its scheme and network: `10` can be ten of the smallest units of an
  asset or ten whole ones.
- A settlement proves nothing: the payment may have moved or not, whatever it says.
- A signed payment is not for a log: whoever has it can spend it until it expires.

## Limits

- A header that is read has at most 16,384 characters, and one that is written at most 8,190.
- A header is base64 of the standard alphabet with its padding, and holds one JSON object in UTF-8. It is refused when
  an object in it repeats a name, or when its JSON is nested 128 levels deep or more, has a number out of range or half of a
  surrogate pair.
- An amount has at most 78 characters: a whole number with no sign and no leading zero, or such a number, a point and more
  digits.
- A network is a CAIP-2 id.
- A scheme, an asset, a receiver, a method, a flow, a transaction and the code of a reason have 1 to 256 visible ASCII
  characters. An empty transaction is read as none. The address of the resource is visible ASCII too, and is not parsed.
- The seconds of a way to pay go from 1 to 4,294,967,295.
- A way to pay that misses a member or breaks a rule is left out. A challenge or a settlement that breaks one is refused. A
  reason that is no code is read as none.

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- The server writes every value of a challenge, and this crate checks only its form. Before anything is signed, compare
  the address with the one that you asked for, and decide on the network, the asset, the amount and the receiver.
- `extra` can hold any character, so it is not for a person.
- The signed payload is only checked to be one plain JSON object: nothing here looks at its signature, or at whether it
  pays what the entry asks.
- No error holds anything of what was received or given. The `Debug` text of a challenge, a way to pay, a payment or a
  settlement holds no address, receiver, `extra`, payload or transaction. That of a way to pay says its scheme, network and
  amount.
- The text of a payment stays in memory, which is not wiped.
- This crate has had no independent security audit.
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
