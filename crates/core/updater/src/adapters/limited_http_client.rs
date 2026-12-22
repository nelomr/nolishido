// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The HTTP client of the updater, over rustls with the process-default provider, which the app
//! installs before any TLS use; this client installs none. Every request has a limit of bytes and
//! of time; no redirect is followed; the system proxy is used.

use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use rustls::crypto::CryptoProvider;
use url::Url;

#[cfg(test)]
mod tests;

/// How long a request may take: in all, and without receiving a byte.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TimeLimits {
    /// From the request to the last byte.
    pub(crate) total: Duration,
    /// Without receiving a byte.
    pub(crate) stall: Duration,
}

/// Why a request gave no body.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FetchError {
    /// No TLS provider or HTTP client, a transport error, a redirect or any other status that is
    /// neither a success nor not found, or a time limit that is over.
    #[error("no complete answer")]
    Unavailable,
    /// The body has more bytes than its limit.
    #[error("the body is over its limit")]
    TooLong,
}

/// Fetches bodies, each within a limit of bytes and the time limits of the client.
pub(crate) struct LimitedHttpClient {
    client: Client,
}

impl LimitedHttpClient {
    /// The client whose requests take at most `limits`.
    ///
    /// # Errors
    ///
    /// [`FetchError::Unavailable`] when no process-default rustls provider is installed or the
    /// HTTP client cannot be built.
    pub(crate) fn new(limits: TimeLimits) -> Result<Self, FetchError> {
        CryptoProvider::get_default().ok_or(FetchError::Unavailable)?;
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(limits.total)
            .read_timeout(limits.stall)
            .build()
            .map_err(|_| FetchError::Unavailable)?;
        Ok(Self { client })
    }

    /// The body at `url`, `None` when not found; it stops as soon as it has more than `most`
    /// bytes. An announced length is not used, since it may be false.
    ///
    /// # Errors
    ///
    /// [`FetchError::TooLong`] when the body has more than `most` bytes, and
    /// [`FetchError::Unavailable`] for any other failure.
    pub(crate) async fn get(&self, url: Url, most: u64) -> Result<Option<Vec<u8>>, FetchError> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| FetchError::Unavailable)?;
        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(FetchError::Unavailable);
        }
        limited_body(response, most).await.map(Some)
    }
}

/// The body of `response`, refused as soon as it has more than `most` bytes.
async fn limited_body(mut response: Response, most: u64) -> Result<Vec<u8>, FetchError> {
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| FetchError::Unavailable)?
    {
        let length = body.len().saturating_add(chunk.len());
        if u64::try_from(length).unwrap_or(u64::MAX) > most {
            return Err(FetchError::TooLong);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}
