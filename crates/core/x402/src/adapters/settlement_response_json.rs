// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON of what a server says of a settlement.

use super::header_text::decoded_header;
use super::json_members::JsonMembers;
use super::plain_json::plain_object;
use crate::domain::{SettlementResponse, X402Error};

/// Reads the value of a [`SettlementResponse::HEADER`] header. A reason that is no code is read as no reason.
///
/// # Errors
///
/// [`X402Error`] when the header is over its limit, is not base64, does not hold one plain JSON object, or has a
/// member that is missing or breaks its rule.
pub fn parse_settlement_response(header: &str) -> Result<SettlementResponse, X402Error> {
    let bytes = decoded_header(header)?;
    let settlement = JsonMembers::of(plain_object(&bytes)?)?;
    SettlementResponse::checked(
        settlement.required("success")?,
        settlement.required("transaction")?,
        settlement.required("network")?,
        settlement.optional("errorReason").unwrap_or_default(),
    )
}
