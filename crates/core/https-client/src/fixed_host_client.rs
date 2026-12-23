// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The client for the one host that the build names.

use reqwest::Client;

use crate::client_rules::{build, client_rules, send};
use crate::{Reply, Request, RequestError};

#[cfg(test)]
mod tests;

/// Asks the one host that the build names, through the HTTP proxy that the system has set, if any.
pub struct FixedHostClient {
    host: &'static str,
    client: Client,
}

impl FixedHostClient {
    /// The client that asks `host` and no other. The proxy is read once, here: a change that comes
    /// later needs another client.
    ///
    /// # Errors
    ///
    /// [`RequestError::TlsUnavailable`] when TLS cannot be used.
    pub fn new(host: &'static str) -> Result<Self, RequestError> {
        let client = build(client_rules().https_only(true))?;
        Ok(Self { host, client })
    }

    /// The reply of the host to `request`.
    ///
    /// # Errors
    ///
    /// The [`RequestError`] that says why there is none.
    pub async fn get(&self, request: &Request<'_>) -> Result<Reply, RequestError> {
        let address = request.address(self.host)?;
        send(&self.client, address, request.time_limit).await
    }
}
