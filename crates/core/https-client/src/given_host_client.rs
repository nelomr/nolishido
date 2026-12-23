// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The client for a host that comes in data.

use std::io;
use std::net::SocketAddr;

use reqwest::Client;

use crate::client_rules::{build, client_rules, send};
use crate::public_lookup::{PublicLookup, system_lookup};
use crate::{Reply, Request, RequestError};

#[cfg(test)]
mod tests;

/// Asks a host that comes in data, only at public addresses and with no proxy.
pub struct GivenHostClient {
    client: Client,
}

impl GivenHostClient {
    /// The client, which takes its host in each request.
    ///
    /// # Errors
    ///
    /// [`RequestError::TlsUnavailable`] when TLS cannot be used.
    pub fn new() -> Result<Self, RequestError> {
        Self::with_lookup(system_lookup)
    }

    /// The client that asks `lookup` for the addresses of a name.
    fn with_lookup<L, F>(lookup: L) -> Result<Self, RequestError>
    where
        L: Fn(String) -> F + Send + Sync + 'static,
        F: Future<Output = io::Result<Vec<SocketAddr>>> + Send + 'static,
    {
        let rules = client_rules()
            .https_only(true)
            .no_proxy()
            .dns_resolver(PublicLookup::new(lookup));
        build(rules).map(|client| Self { client })
    }

    /// The reply of `host` to `request`.
    ///
    /// # Errors
    ///
    /// The [`RequestError`] that says why there is none.
    pub async fn get(&self, host: &str, request: &Request<'_>) -> Result<Reply, RequestError> {
        let address = request.address(host)?;
        send(&self.client, address, request.time_limit).await
    }
}
