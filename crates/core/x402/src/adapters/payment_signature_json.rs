// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON of the message of a payment.

use super::header_text::encoded_header;
use super::payment_required_json::VERSION;
use super::plain_json::plain_object;
use crate::domain::{PaymentRequired, PaymentRequirements, PaymentSignature, X402Error};

/// Writes the value of a [`PaymentSignature::HEADER`] header: the terms of `required` and `accepted` with the
/// characters received, and `payload`.
///
/// `payload` is the JSON object that the scheme of `accepted` asks for, already signed. `accepted` is one of
/// `required`.
///
/// # Errors
///
/// [`X402Error::NotPlainJson`] when `payload` is not one JSON object with no repeated name, and
/// [`X402Error::TooLong`] when the header would be over its limit.
pub fn write_payment_signature(
    required: &PaymentRequired,
    accepted: &PaymentRequirements,
    payload: &str,
) -> Result<PaymentSignature, X402Error> {
    let payload = plain_object(payload.as_bytes())?;
    let message = message_of(required, accepted, payload);
    encoded_header(&message).map(PaymentSignature::new)
}

/// The JSON text of the message: the texts received and `payload`, joined. Each is a whole JSON value, so none can
/// add a member.
fn message_of(required: &PaymentRequired, accepted: &PaymentRequirements, payload: &str) -> String {
    let resource = required.resource();
    let accepted = accepted.received();
    let extensions = required
        .extensions()
        .map_or_default(|extensions| format!(r#","extensions":{extensions}"#));
    format!(
        r#"{{"x402Version":{VERSION},"resource":{resource},"accepted":{accepted},"payload":{payload}{extensions}}}"#
    )
}
