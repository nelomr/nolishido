// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release source over the updater's HTTP client. Only a 404 fetches nothing; any other
//! non-2xx status, a redirect and a transport error make the source unavailable; so do a body over
//! 1 MiB and a request that takes more than 30 seconds.

use std::time::Duration;

use tauri::async_runtime;

use super::limited_http_client::{LimitedHttpClient, TimeLimits};
use crate::domain::{ReleaseLocation, ReleaseSourceError};
use crate::ports::ReleaseSource;

#[cfg(test)]
mod tests;

/// The most bytes of one document: 1 MiB.
const DOCUMENT_BYTES: u64 = 1024 * 1024;

/// The longest one document may take. Both limits are equal, so the one without a byte never acts
/// before the one in all.
const DOCUMENT_TIMES: TimeLimits = TimeLimits {
    total: Duration::from_secs(30),
    stall: Duration::from_secs(30),
};

/// Fetches paths under a release location, over the schemes [`ReleaseLocation`] allows.
pub(crate) struct ReqwestReleaseSource {
    location: ReleaseLocation,
    client: LimitedHttpClient,
}

impl ReqwestReleaseSource {
    /// The release source for `location`.
    ///
    /// # Errors
    ///
    /// [`ReleaseSourceError`] when no process-default rustls provider is installed or the HTTP
    /// client cannot be built.
    pub(crate) fn new(location: ReleaseLocation) -> Result<Self, ReleaseSourceError> {
        let client = LimitedHttpClient::new(DOCUMENT_TIMES).map_err(|_| ReleaseSourceError)?;
        Ok(Self { location, client })
    }
}

impl ReleaseSource for ReqwestReleaseSource {
    /// Blocks its thread on the async runtime until the document is fetched: call it only from a
    /// blocking thread, never from an async task.
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        let url = self.location.url(path).ok_or(ReleaseSourceError)?;
        async_runtime::block_on(self.client.get(url, DOCUMENT_BYTES))
            .map_err(|_| ReleaseSourceError)
    }
}
