// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What is asked of a host, and the address that a host and a path make.

use std::time::Duration;

use reqwest::Url;
use reqwest::header::HeaderValue;

use crate::RequestError;
use crate::payment_header::payment_to_send;

#[cfg(test)]
mod tests;

/// The most bytes of an address that can be sent.
const LONGEST_ADDRESS: usize = 65_534;

/// What is asked of a host: a path with its query, and the longest it may take from the lookup to
/// the last byte, with the check of the certificate. It can carry one payment.
pub struct Request<'a> {
    path: &'a str,
    payment: Option<&'a str>,
    pub(crate) time_limit: Duration,
}

impl<'a> Request<'a> {
    /// The request for `path`, which may take `time_limit` in all.
    #[must_use]
    pub const fn new(path: &'a str, time_limit: Duration) -> Self {
        Self {
            path,
            payment: None,
            time_limit,
        }
    }

    /// This request with `payment` as the value of its `payment-signature` header: 1 to 8,190
    /// characters, each an ASCII letter, a digit, `+`, `/` or `=`. For any other text the client gives
    /// [`RequestError::HeaderRefused`], with nothing sent.
    #[must_use]
    pub const fn with_payment_signature(self, payment: &'a str) -> Self {
        Self {
            payment: Some(payment),
            ..self
        }
    }

    /// The address of this request on `host`: exactly the text that the two make, which no parser
    /// changes.
    ///
    /// # Errors
    ///
    /// [`RequestError::AddressRefused`] when the host is not a plain name, when the path does not
    /// begin with `/`, has a fragment or would be written in another way, or when the address has
    /// more than [`LONGEST_ADDRESS`] bytes.
    pub(crate) fn address(&self, host: &str) -> Result<Url, RequestError> {
        let asked = format!("https://{host}{}", self.path);
        Url::parse(&asked)
            .ok()
            .filter(|url| {
                self.path.starts_with('/')
                    && is_plain(host)
                    && asked.len() <= LONGEST_ADDRESS
                    && url.domain() == Some(host)
                    && url.fragment().is_none()
                    && url.as_str() == asked
            })
            .ok_or(RequestError::AddressRefused)
    }

    /// The value of the `payment-signature` header of this request, or none when it has no payment.
    ///
    /// # Errors
    ///
    /// [`RequestError::HeaderRefused`] when the text of the payment cannot be sent.
    pub(crate) fn payment(&self) -> Result<Option<HeaderValue>, RequestError> {
        self.payment.map(payment_to_send).transpose()
    }
}

/// Whether `host` has only the characters of a name in lower case. A URL parser keeps others too.
fn is_plain(host: &str) -> bool {
    host.bytes()
        .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.'))
}
