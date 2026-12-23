# nolishido-https-client

A Rust library with an HTTPS client whose rules cannot be turned off, for a host named by the build and for one named by data.

## Which client

- **`FixedHostClient`** is for a host that is written into the program. It takes it once, as a `&'static str`, and asks no
  other. Its requests go through the proxy of the system, which is read once, when the client is made.
- **`GivenHostClient`** is for a host that comes in data, such as one read from a document. It takes the host in each
  request and uses no proxy. It looks the name up once for each request and connects only to the addresses of that answer.
  If any of them is not public (a loopback, private or link-local one, for example), the request is refused and nothing is
  sent.

Both are asked with `get`, for a `Request` made of a path with its query and a time limit. The `Reply` gives `status`,
`content_type` and `retry_after` before any byte of the body is read, and `body` then reads it.

## Rules

Neither client has a setting that changes these:

- A request is a `GET` with no body to `https://`, the host and the path, on port 443, over rustls.
- The host is a lower-case name, with no port, no user and no IP address. The path begins with `/`, has no fragment and
  holds nothing that a URL parser would change. Anything else is refused, with nothing sent.
- The only headers are `Host`, `Accept: application/json` and `Accept-Encoding: identity`.
- A request is sent at most once, on a connection of its own, over HTTP/1.1.
- No redirect is followed: it is a reply like any other.
- Nothing is decompressed: a reply with a `Content-Encoding` gives no body.

## Limits

- Each request says how long it may take in all, and each call of `body` how many bytes it may have.
- Connecting has 10 seconds. The head of a reply has to come within 30 seconds of the start of the request, and then the
  body may not go 30 seconds without a byte. These times are fixed.
  The time that the system takes to check a certificate is not counted in any of these times.
- A body over its limit is dropped as soon as it passes it. A body that ends before its announced end is an error, never a
  part of it.

## Failures

A `RequestError` says why there is no client, reply or body. `nothing_was_sent` is true only when it is certain that nothing
was sent. The text of an error holds no host, path or address.

## What the caller gives

- A rustls provider, installed as the default of the process before a client is made. With none, `new` fails with
  `RequestError::TlsUnavailable`.
- A tokio runtime with its time and network drivers on.
- The meaning of a status: a reply of any status is a `Reply`, not an error.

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
        .enable_all()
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

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
