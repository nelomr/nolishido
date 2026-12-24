// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What is asked of the client that sends a request, and the real client as one. The real one only
//! passes each call on.

use std::time::Duration;

use nolishido_https_client::{GivenHostClient, Reply, Request, RequestError};

/// Asks a host that comes in data.
pub(crate) trait HostClient: Sync {
    /// The head of a reply, with its body still to read.
    type Reply: HostReply;

    /// The reply of `host` to a `GET` of `path`, which has its query and may take `time_limit` in all.
    fn get(
        &self,
        host: &str,
        path: &str,
        time_limit: Duration,
    ) -> impl Future<Output = Result<Self::Reply, RequestError>> + Send;
}

/// The head of a reply, whatever its status, and the way to its body.
pub(crate) trait HostReply: Send {
    /// The status, as the host gave it.
    fn status(&self) -> u16;

    /// The `Content-Type`, when it can be read.
    fn content_type(&self) -> Option<&str>;

    /// The `Retry-After`, when it can be read.
    fn retry_after(&self) -> Option<&str>;

    /// The whole body, of at most `most` bytes.
    fn body(self, most: usize) -> impl Future<Output = Result<Vec<u8>, RequestError>> + Send;
}

impl HostClient for GivenHostClient {
    type Reply = Reply;

    async fn get(
        &self,
        host: &str,
        path: &str,
        time_limit: Duration,
    ) -> Result<Reply, RequestError> {
        // The method of the client itself, which stands before that of the trait.
        GivenHostClient::get(self, host, &Request::new(path, time_limit)).await
    }
}

impl HostReply for Reply {
    fn status(&self) -> u16 {
        Reply::status(self)
    }

    fn content_type(&self) -> Option<&str> {
        Reply::content_type(self)
    }

    fn retry_after(&self) -> Option<&str> {
        Reply::retry_after(self)
    }

    async fn body(self, most: usize) -> Result<Vec<u8>, RequestError> {
        Reply::body(self, most).await
    }
}
