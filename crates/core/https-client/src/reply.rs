// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The reply to a request: its head first, and then its body within a limit.

use reqwest::Response;
use reqwest::header::{CONTENT_ENCODING, CONTENT_TYPE, HeaderName, RETRY_AFTER, TRANSFER_ENCODING};

use crate::RequestError;
use crate::payment_header::{PAYMENT_REQUIRED, PAYMENT_RESPONSE, received_text};
use crate::request_thread::ThreadHold;

#[cfg(test)]
mod tests;

/// The head of a reply, whatever its status. Dropping it closes the connection and ends its thread.
pub struct Reply {
    response: Response,
    /// Keeps the runtime of `response`, whose timers panic without it.
    _thread: ThreadHold,
}

impl Reply {
    /// The reply whose head is that of `response`, with the hold on the thread that it came from.
    pub(crate) fn new(response: Response, thread: ThreadHold) -> Self {
        Self {
            response,
            _thread: thread,
        }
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

    /// The `payment-required`, which holds the terms of the server: only when it is there once, with 1
    /// to 16,384 characters, each an ASCII letter, a digit, `+`, `/` or `=`.
    #[must_use]
    pub fn payment_required(&self) -> Option<&str> {
        received_text(self.response.headers(), &PAYMENT_REQUIRED)
    }

    /// The `payment-response`, which holds what the server says of a payment, by the same rule as
    /// [`Self::payment_required`].
    #[must_use]
    pub fn payment_response(&self) -> Option<&str> {
        received_text(self.response.headers(), &PAYMENT_RESPONSE)
    }

    /// The whole body, of at most `most` bytes.
    ///
    /// # Errors
    ///
    /// [`RequestError::BodyTooLong`] when it has more bytes, [`RequestError::BodyEncoded`] when
    /// the reply has a `Content-Encoding`, or a `Transfer-Encoding` other than `chunked`, and
    /// [`RequestError::NoReply`] when it does not come whole or in time.
    pub async fn body(mut self, most: usize) -> Result<Vec<u8>, RequestError> {
        if self.is_encoded() {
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

    /// Whether the server says that the bytes that it sends are not those of the body.
    fn is_encoded(&self) -> bool {
        let headers = self.response.headers();
        let mut transfers = headers.get_all(TRANSFER_ENCODING).iter();
        headers.contains_key(CONTENT_ENCODING)
            || transfers.any(|transfer| !transfer.as_bytes().eq_ignore_ascii_case(b"chunked"))
    }

    fn header(&self, name: &HeaderName) -> Option<&str> {
        self.response.headers().get(name)?.to_str().ok()
    }
}
