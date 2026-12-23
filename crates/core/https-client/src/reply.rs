// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The reply to a request: its head first, and then its body within a limit.

use reqwest::Response;
use reqwest::header::{CONTENT_ENCODING, CONTENT_TYPE, HeaderName, RETRY_AFTER};

use crate::RequestError;

#[cfg(test)]
mod tests;

/// The head of a reply, whatever its status. Dropping it closes the connection.
pub struct Reply {
    response: Response,
}

impl Reply {
    /// The reply whose head is that of `response`.
    pub(crate) fn new(response: Response) -> Self {
        Self { response }
    }

    /// The status, as the server gave it.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.response.status().as_u16()
    }

    /// The `Content-Type`: the first one, when it is visible ASCII text.
    #[must_use]
    pub fn content_type(&self) -> Option<&str> {
        self.header(&CONTENT_TYPE)
    }

    /// The `Retry-After`: the first one, when it is visible ASCII text.
    #[must_use]
    pub fn retry_after(&self) -> Option<&str> {
        self.header(&RETRY_AFTER)
    }

    /// The whole body, of at most `most` bytes.
    ///
    /// # Errors
    ///
    /// [`RequestError::BodyTooLong`] when it has more bytes, [`RequestError::BodyEncoded`] when
    /// the reply has a `Content-Encoding`, and [`RequestError::NoReply`] when it does not come
    /// whole or in time.
    pub async fn body(mut self, most: usize) -> Result<Vec<u8>, RequestError> {
        if self.response.headers().contains_key(CONTENT_ENCODING) {
            return Err(RequestError::BodyEncoded);
        }
        // The length that the server announces is not used: it may be false.
        let mut body = Vec::new();
        while let Some(chunk) = self
            .response
            .chunk()
            .await
            .map_err(|_| RequestError::NoReply)?
        {
            if body.len().saturating_add(chunk.len()) > most {
                return Err(RequestError::BodyTooLong);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    fn header(&self, name: &HeaderName) -> Option<&str> {
        self.response.headers().get(name)?.to_str().ok()
    }
}
