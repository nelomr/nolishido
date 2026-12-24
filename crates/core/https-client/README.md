# nolishido-https-client

[![crates.io](https://img.shields.io/crates/v/nolishido-https-client?style=flat-square)](https://crates.io/crates/nolishido-https-client)
[![docs.rs](https://img.shields.io/docsrs/nolishido-https-client?style=flat-square)](https://docs.rs/nolishido-https-client)
[![Licence](https://img.shields.io/crates/l/nolishido-https-client?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library with an HTTPS client whose rules cannot be turned off, for a host named by the build and for one named by data.
It builds for native targets only.

## Install

```sh
cargo add nolishido-https-client
```

It needs a tokio runtime and a rustls provider; see what the caller gives, below.

## Which client

- **`FixedHostClient`** is for a host that is written into the program. It takes it once, as a `&'static str`, and asks
  no other. Its requests go through the HTTP proxy that the environment or the system has set, if any, which is read
  once, when the client is made.
- **`GivenHostClient`** is for a host that comes in data, such as one read from a document. It takes the host in each
  request and uses no proxy. It looks the name up once for each request and connects only to the addresses of that answer.
  If any of them is not public (a loopback, private or link-local one, for example), the request is refused and nothing is
  sent.

Both are asked with `get`, for a `Request` made of a path with its query and a time limit. The `Reply` gives `status`,
`content_type`, `retry_after`, `payment_required` and `payment_response` before any byte of the body is read, and `body`
then reads it.

## Rules

Neither client has a setting that changes these:

- A request is a `GET` with no body to `https://`, the host and the path, on port 443, over rustls.
- The host is a name made only of lower-case letters, digits, `-`, `_` and `.`, with no port, no user and no IP address. The
  path begins with `/`, has no fragment and holds nothing that a URL parser would change. The whole address has at most
  65,534 bytes. Anything else is refused, with nothing sent.
- The only headers are `Host`, `Accept: application/json` and `Accept-Encoding: identity`, and `payment-signature` when
  the request is given a payment with `Request::with_payment_signature`. No caller can name a header.
- A payment is 1 to 8,190 characters, each an ASCII letter, a digit, `+`, `/` or `=`. Any other text is refused, with
  nothing sent. It goes with its request alone.
- A reply gives its `payment-required` and its `payment-response`, whatever its status, each only when it is there once,
  with 1 to 16,384 of those characters. In any other case it counts as not there.
- A payment and those two headers are not decoded nor read, and no payment is checked against the terms.
- A request is sent at most once, on a connection of its own, over HTTP/1.1.
- No redirect is followed: it is a reply like any other.
- Nothing is decompressed: a reply with a `Content-Encoding`, or with a `Transfer-Encoding` other than `chunked`, gives no
  body.
- Each request has a thread of its own, so that nothing slow in it holds the runtime of the caller. The thread ends with the
  request or with its `Reply`, or, after a failure, once nothing blocks it any more.
- A request that is dropped, or whose time is over, is not sent later.

## Limits

- Each request says how long it may take in all, and each call of `body` how many bytes it may have. The time counts
  everything from the lookup of the name to the last byte of the body, with the check of the certificate.
- Connecting has 10 seconds. The head of a reply has to come within 30 seconds of the start of the request, and then the
  body may not go 30 seconds without a byte. These times are fixed, and they are not looked at while a certificate is
  checked: only the time of the request is.
- A body over its limit is dropped as soon as it passes it. A body that ends before its announced end is an error, never a
  part of it.

## Failures

A `RequestError` says why there is no client, reply or body. `nothing_was_sent` is true only when it is certain that
nothing was sent. A payment that cannot be sent gives `RequestError::HeaderRefused`, before the name of the host is
looked up. The text of an error holds no host, path, address or payment. The `debug` and `trace` records of `reqwest`,
`hyper_util` and `rustls` can: keep them out of the log. Keep `rustls_platform_verifier`, a target of its own, off, in a
release too: at `error` it writes the text of the system on a certificate, which can hold a name that the server chose.

## What the caller gives

- A provider of `rustls` 0.23 (another version of `rustls` does not count), installed as the default of the process
  before a client is made. With none, `new` fails with `RequestError::TlsUnavailable`.
- A `tokio` 1 runtime (features `rt` and `time`) with its timer on. A thread has to run it: with `Handle::block_on` on a
  current-thread runtime that no thread runs, the limits of time may not hold. `body` is awaited on a runtime that lives
  until it ends.
- The meaning of a status: a reply of any status is a `Reply`, not an error.
- The care of a payment, when there is one: keep it out of every log, since whoever has it may be able to spend it, and
  write a note before the request, since a request with no reply may have left.

## Use

```rust,no_run
use std::error::Error;
use std::time::Duration;

use nolishido_https_client::{FixedHostClient, Request};

fn main() -> Result<(), Box<dyn Error>> {
    // Once, before the first client. Here the provider is that of aws-lc-rs.
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| "a provider was installed before")?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;

    runtime.block_on(async {
        let client = FixedHostClient::new("api.library.example")?;
        let request = Request::new("/books?title=dune", Duration::from_secs(20));
        let reply = client.get(&request).await?;
        if reply.status() == 200 {
            let body = reply.body(64 * 1024).await?;
            println!("{} bytes", body.len());
        }
        Ok(())
    })
}
```

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- What `GivenHostClient` protects against, and what stays open:
  [threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md). That page does not cover
  `FixedHostClient`: its rules are those above.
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
