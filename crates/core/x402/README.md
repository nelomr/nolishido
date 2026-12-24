# nolishido-x402

A Rust library that reads what a 402 asks and what a settlement says, by x402 version 2, and writes the message of a
payment that somebody else signed. Nothing here pays: it does no I/O, holds no key, chooses no way to pay and signs
nothing. Nothing uses it and it is not published.

## What it does

- `parse_payment_required` reads the value of a `payment-required` header: the address of the resource and the ways to
  pay for it.
- `write_payment_signature` writes the value of a `payment-signature` header: the resource, the way to pay and any
  extensions with the characters received, and the signed payload that you give.
- `parse_settlement_response` reads the value of a `payment-response` header: success, transaction, network and the code
  of the reason.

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

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
