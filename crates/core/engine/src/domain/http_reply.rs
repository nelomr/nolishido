// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use super::Failure;

/// The type of a body that is read.
const JSON_TYPE: &str = "application/json";

/// The most seconds that a reply can ask to wait.
const MOST_SECONDS: u32 = 86_400;

/// The most digits of the seconds that a reply asks to wait.
const MOST_DIGITS: usize = 5;

/// The reply that ends the request of a plan, as whoever fetched it received it.
///
/// Nothing here proves that it came from the host that was asked: anyone can build one. A body that was cut
/// short is no reply; the run then ends with [`NoReply::Unanswered`].
///
/// Its `Debug` says its status alone.
pub struct HttpReply {
    status: u16,
    is_json: bool,
    /// The seconds to wait before asking again, when the reply says them as they are read.
    retry_after: Option<u32>,
    body: Vec<u8>,
}

impl HttpReply {
    /// The most bytes of a body that is read. Whoever receives a body can stop one byte after them.
    pub const MOST_BODY_BYTES: usize = 1_048_576;

    /// The reply with `status` and `body`, which says neither its type nor when to ask again.
    #[must_use]
    pub fn new(status: u16, body: Vec<u8>) -> Self {
        Self {
            status,
            is_json: false,
            retry_after: None,
            body,
        }
    }

    /// This reply with `content_type` as the value of its `Content-Type`, in the place of any given before.
    #[must_use]
    pub fn with_content_type(self, content_type: &str) -> Self {
        Self {
            is_json: is_json_type(content_type),
            ..self
        }
    }

    /// This reply with `retry_after` as the value of its `Retry-After`, in the place of any given before.
    /// Only 1 to 5 digits, up to 86,400 seconds, are read: a date would need a clock.
    #[must_use]
    pub fn with_retry_after(self, retry_after: &str) -> Self {
        Self {
            retry_after: seconds_to_wait(retry_after),
            ..self
        }
    }

    /// The body, when it can be read as a response.
    ///
    /// # Errors
    ///
    /// The first [`Failure`] in this order: that of a status that is not 200, [`Failure::NotJson`] for
    /// another type, and [`Failure::TooLarge`] for more than [`MOST_BODY_BYTES`](Self::MOST_BODY_BYTES).
    pub(super) fn into_response(self) -> Result<Vec<u8>, Failure> {
        match self.status {
            200 => {}
            402 => return Err(Failure::PaymentAsked),
            429 => {
                return Err(Failure::TooManyRequests {
                    retry_after: self.retry_after,
                });
            }
            status => return Err(Failure::Status { status }),
        }
        if !self.is_json {
            return Err(Failure::NotJson);
        }
        if self.body.len() > Self::MOST_BODY_BYTES {
            return Err(Failure::TooLarge);
        }
        Ok(self.body)
    }
}

impl fmt::Debug for HttpReply {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HttpReply")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

/// Whether `content_type`, without its parameters, is that of JSON.
fn is_json_type(content_type: &str) -> bool {
    let media_type = content_type
        .split_once(';')
        .map_or(content_type, |(media_type, _)| media_type);
    media_type
        .trim_end_matches([' ', '\t'])
        .eq_ignore_ascii_case(JSON_TYPE)
}

/// The seconds that `retry_after` writes as digits alone; nothing when they are too many or it is no number.
fn seconds_to_wait(retry_after: &str) -> Option<u32> {
    if retry_after.len() > MOST_DIGITS || !retry_after.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    retry_after
        .parse()
        .ok()
        .filter(|seconds| *seconds <= MOST_SECONDS)
}

/// Why a request got no reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoReply {
    /// The request never left.
    NotSent,
    /// The request left, or may have, and no whole reply came.
    Unanswered,
}
