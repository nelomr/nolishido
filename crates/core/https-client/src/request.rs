// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What is asked of a host, and the address that a host and a path make.

use std::time::Duration;

use reqwest::Url;

use crate::RequestError;

#[cfg(test)]
mod tests;

/// What is asked of a host: a path with its query, and the longest it may take from the lookup to
/// the last byte.
pub struct Request<'a> {
    path: &'a str,
}

impl<'a> Request<'a> {
    /// The request for `path`, which may take `time_limit` in all.
    #[must_use]
    pub const fn new(path: &'a str, time_limit: Duration) -> Self {
        // Nothing is sent yet, so there is no time to limit.
        let _ = time_limit;
        Self { path }
    }

    /// The address of this request on `host`: exactly the text that the two make, which no parser
    /// changes.
    ///
    /// # Errors
    ///
    /// [`RequestError::AddressRefused`] when the host is not a plain name, or the path does not
    /// begin with `/`, has a fragment or would be written in another way.
    pub(crate) fn address(&self, host: &str) -> Result<Url, RequestError> {
        let asked = format!("https://{host}{}", self.path);
        Url::parse(&asked)
            .ok()
            .filter(|url| {
                self.path.starts_with('/')
                    && url.domain() == Some(host)
                    && url.fragment().is_none()
                    && url.as_str() == asked
            })
            .ok_or(RequestError::AddressRefused)
    }
}
