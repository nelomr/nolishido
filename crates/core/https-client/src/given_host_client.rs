// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The client for a host that comes in data.

use std::future::ready;
use std::net::IpAddr;

use crate::public_address::is_public;
use crate::{Reply, Request, RequestError};

/// Asks a host that comes in data, only at public addresses and with no proxy.
pub struct GivenHostClient(());

impl GivenHostClient {
    /// The client, which takes its host in each request.
    ///
    /// # Errors
    ///
    /// [`RequestError::TlsUnavailable`] when TLS cannot be used.
    pub fn new() -> Result<Self, RequestError> {
        Ok(Self(()))
    }

    /// The reply of `host` to `request`.
    ///
    /// # Errors
    ///
    /// The [`RequestError`] that says why there is none.
    pub async fn get(&self, host: &str, request: &Request<'_>) -> Result<Reply, RequestError> {
        request.address(host)?;
        // No name is looked up yet, so there is no address to connect to.
        let addresses: [IpAddr; 0] = [];
        if !addresses.into_iter().all(is_public) {
            return Err(RequestError::HostNotPublic);
        }
        ready(Err(RequestError::NotConnected)).await
    }
}
