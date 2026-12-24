// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use super::X402Error;
use super::network_id::is_network_id;
use super::visible_text::is_visible_name;

/// What a server says of a payment that it was sent. It proves nothing: the payment may have moved or not,
/// whatever it says.
pub struct SettlementResponse {
    success: bool,
    transaction: Option<String>,
    network: String,
    error_reason: Option<String>,
}

impl SettlementResponse {
    /// The name of the header that carries it, in lower case.
    pub const HEADER: &'static str = "payment-response";

    /// The settlement with these values, refused when `network` or `transaction` breaks its rule. An empty
    /// `transaction` is none, and so is an `error_reason` that is no code.
    pub(crate) fn checked(
        success: bool,
        transaction: String,
        network: String,
        error_reason: Option<String>,
    ) -> Result<Self, X402Error> {
        let transaction = Some(transaction).filter(|text| !text.is_empty());
        if !is_network_id(&network) || !transaction.as_deref().is_none_or(is_visible_name) {
            return Err(X402Error::MemberRefused);
        }
        Ok(Self {
            success,
            transaction,
            network,
            error_reason: error_reason.filter(|reason| is_visible_name(reason)),
        })
    }

    /// Whether the server says that the payment was settled.
    #[must_use]
    pub fn success(&self) -> bool {
        self.success
    }

    /// The transaction of the payment, when the server names one. It can be there with no success.
    #[must_use]
    pub fn transaction(&self) -> Option<&str> {
        self.transaction.as_deref()
    }

    /// The network of the payment, as a CAIP-2 id.
    #[must_use]
    pub fn network(&self) -> &str {
        &self.network
    }

    /// The reason that the server gives, when it is a code, also of a settlement that says success.
    #[must_use]
    pub fn error_reason(&self) -> Option<&str> {
        self.error_reason.as_deref()
    }
}

/// Says only whether the server says success: the transaction leads to who paid.
impl fmt::Debug for SettlementResponse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SettlementResponse")
            .field("success", &self.success)
            .finish_non_exhaustive()
    }
}
