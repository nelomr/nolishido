// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use super::network_id::is_network_id;
use super::visible_text::is_visible_name;
use super::{Amount, X402Error};

/// The values of a way to pay, as read. Only its amount is checked yet. It has no debug text, since it holds who
/// is paid.
pub(crate) struct PaymentRequirementsParts {
    /// The whole JSON text of the way to pay, with the characters received.
    pub(crate) received: String,
    pub(crate) scheme: String,
    pub(crate) network: String,
    pub(crate) amount: Amount,
    pub(crate) asset: String,
    pub(crate) pay_to: String,
    pub(crate) max_timeout_seconds: u32,
    pub(crate) asset_transfer_method: Option<String>,
    pub(crate) payment_flow: Option<String>,
    pub(crate) extra: Option<String>,
}

impl PaymentRequirementsParts {
    /// Whether each value follows its rule.
    fn follow_their_rules(&self) -> bool {
        let names = [&self.scheme, &self.asset, &self.pay_to];
        let optional_names = [&self.asset_transfer_method, &self.payment_flow];
        is_network_id(&self.network)
            && self.max_timeout_seconds > 0
            && names
                .into_iter()
                .chain(optional_names.into_iter().flatten())
                .all(|name| is_visible_name(name))
    }
}

/// One way to pay that a 402 lists.
pub struct PaymentRequirements(PaymentRequirementsParts);

impl PaymentRequirements {
    /// The way to pay of `parts`, refused when one of them breaks its rule.
    pub(crate) fn checked(parts: PaymentRequirementsParts) -> Result<Self, X402Error> {
        if parts.follow_their_rules() {
            Ok(Self(parts))
        } else {
            Err(X402Error::MemberRefused)
        }
    }

    /// The whole way to pay, with the characters received.
    pub(crate) fn received(&self) -> &str {
        &self.0.received
    }

    /// The scheme of the payment, such as `exact`.
    #[must_use]
    pub fn scheme(&self) -> &str {
        &self.0.scheme
    }

    /// The network of the payment, as a CAIP-2 id.
    #[must_use]
    pub fn network(&self) -> &str {
        &self.0.network
    }

    /// How much is asked, in the unit that the scheme and the network tell.
    #[must_use]
    pub fn amount(&self) -> &Amount {
        &self.0.amount
    }

    /// The asset to pay with.
    #[must_use]
    pub fn asset(&self) -> &str {
        &self.0.asset
    }

    /// The receiver of the payment.
    #[must_use]
    pub fn pay_to(&self) -> &str {
        &self.0.pay_to
    }

    /// The most seconds that the payment may take.
    #[must_use]
    pub fn max_timeout_seconds(&self) -> u32 {
        self.0.max_timeout_seconds
    }

    /// The member `assetTransferMethod` of `extra`, when it is there.
    #[must_use]
    pub fn asset_transfer_method(&self) -> Option<&str> {
        self.0.asset_transfer_method.as_deref()
    }

    /// The member `paymentFlow` of `extra`, when it is there.
    #[must_use]
    pub fn payment_flow(&self) -> Option<&str> {
        self.0.payment_flow.as_deref()
    }

    /// The data of the scheme, when there is any: the JSON object, with the characters received. Its values are not
    /// checked, but for the two members that have a function of their own: they can hold any character, so they are
    /// not for a person.
    #[must_use]
    pub fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
    }
}

/// Says only the scheme, the network and the amount: the receiver says who is paid, and `extra` can lead to who
/// pays.
impl fmt::Debug for PaymentRequirements {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaymentRequirements")
            .field("scheme", &self.0.scheme)
            .field("network", &self.0.network)
            .field("amount", &self.0.amount)
            .finish_non_exhaustive()
    }
}
