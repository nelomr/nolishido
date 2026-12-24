// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The headers of a payment: their names, and one rule for the text of what is sent and of what is
//! received. The text is not decoded.

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

use crate::RequestError;

/// The header of a request that carries its payment.
pub(crate) const PAYMENT_SIGNATURE: HeaderName = HeaderName::from_static("payment-signature");

/// The header of a reply that carries the terms of the server.
pub(crate) const PAYMENT_REQUIRED: HeaderName = HeaderName::from_static("payment-required");

/// The header of a reply that carries what the server says of a payment.
pub(crate) const PAYMENT_RESPONSE: HeaderName = HeaderName::from_static("payment-response");

/// The most characters of a payment that is sent.
const MOST_SENT: usize = 8_190;

/// The most characters of a header that is received.
const MOST_RECEIVED: usize = 16_384;

/// The value of the header that carries `payment`, marked so that its debug text does not hold it.
///
/// # Errors
///
/// [`RequestError::HeaderRefused`] when `payment` does not have 1 to [`MOST_SENT`] characters of
/// base64.
pub(crate) fn payment_to_send(payment: &str) -> Result<HeaderValue, RequestError> {
    let mut value = Some(payment)
        .filter(|payment| is_base64_text(payment, MOST_SENT))
        .and_then(|payment| HeaderValue::from_str(payment).ok())
        .ok_or(RequestError::HeaderRefused)?;
    value.set_sensitive(true);
    Ok(value)
}

/// The text of the header `name` of a payment in `headers`: only when it is there once, with 1 to
/// [`MOST_RECEIVED`] characters of base64.
pub(crate) fn received_text<'h>(headers: &'h HeaderMap, name: &HeaderName) -> Option<&'h str> {
    let mut values = headers.get_all(name).iter();
    let (Some(value), None) = (values.next(), values.next()) else {
        return None;
    };
    value
        .to_str()
        .ok()
        .filter(|text| is_base64_text(text, MOST_RECEIVED))
}

/// Whether `text` has 1 to `most` characters, all of the standard alphabet of base64 or its padding.
/// None of them can end a header or join two.
fn is_base64_text(text: &str, most: usize) -> bool {
    (1..=most).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
}
