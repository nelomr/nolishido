// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rules that every request follows, and how it is sent.

use std::error::Error;
use std::iter::successors;
use std::time::Duration;

use reqwest::header::{ACCEPT, ACCEPT_ENCODING, HeaderMap, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, ClientBuilder, Url, retry};
use rustls::crypto::CryptoProvider;
use tokio::time::timeout;

use crate::payment_header::PAYMENT_SIGNATURE;
use crate::request_thread::on_a_thread;
use crate::{Reply, Request, RequestError};

#[cfg(test)]
mod tests;

/// The longest that a connection may take: the lookup, the tunnel of a proxy and TLS. It is not
/// looked at while a certificate is checked.
const CONNECT_LIMIT: Duration = Duration::from_secs(10);

/// The longest from the start of a request to the head of its reply, and then between two bytes of
/// the body. It is not looked at while a certificate is checked.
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

/// The client that follows `rules`. The provider of TLS is looked for before, since the builder
/// stops the program when there is none.
///
/// # Errors
///
/// [`RequestError::TlsUnavailable`] when there is no provider, or the client cannot be built.
pub(crate) fn build(rules: ClientBuilder) -> Result<Client, RequestError> {
    CryptoProvider::get_default().ok_or(RequestError::TlsUnavailable)?;
    rules.build().map_err(|_| RequestError::TlsUnavailable)
}

/// The reply of `host` to `request`, asked by `client`. The address and the payment are checked before
/// anything is looked up.
///
/// # Errors
///
/// [`RequestError::AddressRefused`] and then [`RequestError::HeaderRefused`] when the request cannot
/// be made, and those of [`send`].
pub(crate) async fn ask(
    client: &Client,
    host: &str,
    request: &Request<'_>,
) -> Result<Reply, RequestError> {
    let address = request.address(host)?;
    let payment = request.payment()?;
    send(client, address, payment, request.time_limit).await
}

/// The reply of `address` to a `GET` that carries `payment`, if there is one, beside the headers of
/// [`client_rules`]. The payment is of this request and never of the client. The request may take
/// `time_limit` from this call to the last byte of the body, with the check of the certificate. It has
/// a thread of its own, so nothing slow in it holds the thread that waits here. Dropping this future
/// cancels the request: what was not sent is not sent later.
///
/// # Errors
///
/// [`RequestError::HostNotPublic`] when the lookup of the client refuses the host,
/// [`RequestError::NotConnected`] only when it is certain that nothing was sent, as when the system
/// gives no thread, and
/// [`RequestError::NoReply`] for any other failure.
pub(crate) async fn send(
    client: &Client,
    address: Url,
    payment: Option<HeaderValue>,
    time_limit: Duration,
) -> Result<Reply, RequestError> {
    let payment = payment.map(|payment| (PAYMENT_SIGNATURE, payment));
    let request = client
        .get(address)
        .headers(HeaderMap::from_iter(payment))
        .timeout(time_limit);
    let exchange = async { request.send().await.map_err(|error| failure(&error)) };
    let (response, thread) = timeout(time_limit, on_a_thread(exchange))
        .await
        .map_err(|_| RequestError::NoReply)??;
    Ok(Reply::new(response, thread))
}

/// What `error` tells of a request, without the address that its text holds. A refusal of the lookup
/// is among its sources, and counts as a failure to connect too, so it is looked for first. A time
/// in all that is over while connecting counts as a request that may have left.
fn failure(error: &reqwest::Error) -> RequestError {
    let refusal = successors(error.source(), |&source| source.source())
        .find_map(|source| source.downcast_ref::<RequestError>());
    if let Some(&refusal) = refusal {
        refusal
    } else if error.is_connect() {
        RequestError::NotConnected
    } else {
        RequestError::NoReply
    }
}
