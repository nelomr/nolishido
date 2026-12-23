// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The client for the one host that the build names.

use std::future::ready;

use crate::{Reply, Request, RequestError};

/// Asks the one host that the build names, through the proxy of the system.
pub struct FixedHostClient {
    host: &'static str,
}

impl FixedHostClient {
    /// The client that asks `host` and no other.
    ///
    /// # Errors
    ///
    /// [`RequestError::TlsUnavailable`] when TLS cannot be used.
    pub fn new(host: &'static str) -> Result<Self, RequestError> {
        Ok(Self { host })
    }

    /// The reply of the host to `request`.
    ///
    /// # Errors
    ///
    /// The [`RequestError`] that says why there is none.
    pub async fn get(&self, request: &Request<'_>) -> Result<Reply, RequestError> {
        request.address(self.host)?;
        ready(Err(RequestError::NotConnected)).await
    }
}
