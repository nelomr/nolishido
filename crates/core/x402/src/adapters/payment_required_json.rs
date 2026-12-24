// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON of what a 402 asks.

use serde_json::value::RawValue;

use super::header_text::decoded_header;
use super::json_members::JsonMembers;
use super::plain_json::plain_object;
use crate::domain::{
    Amount, PaymentRequired, PaymentRequirements, PaymentRequirementsParts, X402Error,
};

/// The JSON text of the version of the protocol that is read and written.
pub(super) const VERSION: &str = "2";

/// Reads the value of a [`PaymentRequired::HEADER`] header. A way to pay that misses a member or breaks a rule is
/// left out, and the others are given.
///
/// # Errors
///
/// [`X402Error`] when the header is over its limit, is not base64, does not hold one plain JSON object, is of
/// another version of the protocol, has no resource or no list of ways to pay, or has a resource whose address is
/// missing or has a character that is not visible ASCII.
pub fn parse_payment_required(header: &str) -> Result<PaymentRequired, X402Error> {
    let bytes = decoded_header(header)?;
    let challenge = JsonMembers::of(plain_object(&bytes)?)?;
    require_version(&challenge)?;
    let resource = challenge.required::<&RawValue>("resource")?.get();
    let resource_url = JsonMembers::of(resource)?.required("url")?;
    let extensions = challenge.optional::<&RawValue>("extensions")?;
    let entries: Vec<&RawValue> = challenge.required("accepts")?;
    let accepts = entries
        .into_iter()
        .filter_map(|entry| way_to_pay(entry.get()).ok())
        .collect();
    PaymentRequired::checked(
        resource.to_owned(),
        resource_url,
        accepts,
        extensions.map(|extensions| extensions.get().to_owned()),
    )
}

/// Refuses a challenge of another version than [`VERSION`], or that says none.
fn require_version(challenge: &JsonMembers<'_>) -> Result<(), X402Error> {
    let version: &RawValue = challenge.required("x402Version")?;
    if version.get() == VERSION {
        Ok(())
    } else {
        Err(X402Error::OtherVersion)
    }
}

/// The way to pay that the JSON text `received` describes.
fn way_to_pay(received: &str) -> Result<PaymentRequirements, X402Error> {
    let entry = JsonMembers::of(received)?;
    let extra = entry.optional::<&RawValue>("extra")?.map(RawValue::get);
    let scheme_data = extra.map(JsonMembers::of).transpose()?;
    PaymentRequirements::checked(PaymentRequirementsParts {
        received: received.to_owned(),
        scheme: entry.required("scheme")?,
        network: entry.required("network")?,
        amount: Amount::checked(entry.required("amount")?)?,
        asset: entry.required("asset")?,
        pay_to: entry.required("payTo")?,
        max_timeout_seconds: entry.required("maxTimeoutSeconds")?,
        asset_transfer_method: optional_text(scheme_data.as_ref(), "assetTransferMethod")?,
        payment_flow: optional_text(scheme_data.as_ref(), "paymentFlow")?,
        extra: extra.map(str::to_owned),
    })
}

/// The text `name` of the data of the scheme, when there is such data and it has that member.
fn optional_text(
    scheme_data: Option<&JsonMembers<'_>>,
    name: &str,
) -> Result<Option<String>, X402Error> {
    scheme_data.map_or(Ok(None), |members| members.optional(name))
}
