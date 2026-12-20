// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The `reqwest::blocking` release source over rustls with the process-default provider, which the
//! app installs before any TLS use; this source installs none. Only a 404 fetches nothing; any
//! other non-2xx status, a redirect and a transport error make the source unavailable; a body over
//! 1 MiB is refused; a request times out after 30 seconds; the system proxy is used.

use std::io::Read;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use reqwest::redirect::Policy;
use rustls::crypto::CryptoProvider;

use crate::domain::{ReleaseLocation, ReleaseSourceError};
use crate::ports::ReleaseSource;

#[cfg(test)]
mod tests;

/// The most bytes one fetch returns: 1 MiB.
const BODY_CAP: u64 = 1024 * 1024;

/// The longest one fetch may take.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Fetches paths under a release location, over the schemes [`ReleaseLocation`] allows.
pub(crate) struct ReqwestReleaseSource {
    location: ReleaseLocation,
    client: Client,
}

impl ReqwestReleaseSource {
    /// The release source for `location`. Build and drop it outside an async context, as
    /// `reqwest::blocking` requires.
    ///
    /// # Errors
    ///
    /// [`ReleaseSourceError`] when no process-default rustls provider is installed or the HTTP
    /// client cannot be built.
    pub(crate) fn new(location: ReleaseLocation) -> Result<Self, ReleaseSourceError> {
        CryptoProvider::get_default().ok_or(ReleaseSourceError)?;
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(TIMEOUT)
            .build()
            .map_err(|_| ReleaseSourceError)?;
        Ok(Self { location, client })
    }
}

impl ReleaseSource for ReqwestReleaseSource {
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        let url = self.location.url(path).ok_or(ReleaseSourceError)?;
        let response = self
            .client
            .get(url)
            .send()
            .map_err(|_| ReleaseSourceError)?;
        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(ReleaseSourceError);
        }
        capped_body(response).map(Some)
    }
}

/// The body of `response`, refused when it is over [`BODY_CAP`] bytes.
fn capped_body(response: Response) -> Result<Vec<u8>, ReleaseSourceError> {
    let mut body = Vec::new();
    response
        .take(BODY_CAP + 1)
        .read_to_end(&mut body)
        .map_err(|_| ReleaseSourceError)?;
    let within_cap = u64::try_from(body.len()).is_ok_and(|length| length <= BODY_CAP);
    within_cap.then_some(body).ok_or(ReleaseSourceError)
}
