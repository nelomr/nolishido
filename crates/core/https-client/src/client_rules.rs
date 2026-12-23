// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rules that every request follows, and the one function that sends it.

use std::time::Duration;

use reqwest::header::{ACCEPT, ACCEPT_ENCODING, HeaderMap, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, ClientBuilder, Url, retry};

use crate::{Reply, RequestError};

#[cfg(test)]
mod tests;

/// The longest that a connection may take: the lookup, the tunnel of a proxy and TLS.
const CONNECT_LIMIT: Duration = Duration::from_secs(10);

/// The longest that a reply may go without giving a byte.
const STALL_LIMIT: Duration = Duration::from_secs(30);

/// The rules that both clients start from. Those that repeat a default are here because another
/// crate of the build can change it, by turning a feature of `reqwest` on: the decoding of bodies,
/// HTTP/2 with its repeats, and a TLS that is not that of rustls.
pub(crate) fn client_rules() -> ClientBuilder {
    Client::builder()
        .redirect(Policy::none())
        .referer(false)
        .pool_max_idle_per_host(0)
        .http1_only()
        .retry(retry::never())
        .default_headers(HeaderMap::from_iter([
            (ACCEPT, HeaderValue::from_static("application/json")),
            (ACCEPT_ENCODING, HeaderValue::from_static("identity")),
        ]))
        .no_gzip()
        .no_brotli()
        .no_zstd()
        .no_deflate()
        .tls_backend_rustls()
        .connect_timeout(CONNECT_LIMIT)
        .read_timeout(STALL_LIMIT)
}

/// The reply of `address` to a `GET`, which may take `time_limit` from the lookup to the last byte
/// of the body.
///
/// # Errors
///
/// [`RequestError::NotConnected`] only when it is certain that nothing was sent, and
/// [`RequestError::NoReply`] for any other failure.
pub(crate) async fn send(
    client: &Client,
    address: Url,
    time_limit: Duration,
) -> Result<Reply, RequestError> {
    client
        .get(address)
        .timeout(time_limit)
        .send()
        .await
        .map(Reply::new)
        .map_err(|error| failure(&error))
}

/// What `error` tells of a request, without the address that its text holds. A time in all that is
/// over while connecting counts as a request that may have left.
fn failure(error: &reqwest::Error) -> RequestError {
    if error.is_connect() {
        RequestError::NotConnected
    } else {
        RequestError::NoReply
    }
}
