// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The reply to a request: its head first, and then its body within a limit.

use std::convert::Infallible;
use std::future::ready;

use crate::RequestError;

/// The head of a reply, whatever its status. Dropping it closes the connection.
pub struct Reply {
    /// No reply can exist while no request leaves.
    never: Infallible,
}

impl Reply {
    /// The status, as the server gave it.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self.never {}
    }

    /// The `Content-Type`, when the reply has one that is text.
    #[must_use]
    pub fn content_type(&self) -> Option<&str> {
        match self.never {}
    }

    /// The `Retry-After`, when the reply has one that is text.
    #[must_use]
    pub fn retry_after(&self) -> Option<&str> {
        match self.never {}
    }

    /// The whole body, of at most `most` bytes.
    ///
    /// # Errors
    ///
    /// [`RequestError::BodyTooLong`] when it has more bytes, [`RequestError::BodyEncoded`] when
    /// the reply has a `Content-Encoding`, and [`RequestError::NoReply`] when it does not come
    /// whole or in time.
    pub async fn body(self, most: usize) -> Result<Vec<u8>, RequestError> {
        ready(most).await;
        match self.never {}
    }
}
