// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::network_id::is_network_id;
use super::visible_text::is_visible_name;
use super::{Amount, X402Error};

/// The values of a way to pay, as read. Only its amount is checked yet.
#[derive(Debug)]
pub(crate) struct PaymentRequirementsParts {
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
#[derive(Debug)]
pub struct PaymentRequirements(PaymentRequirementsParts);

impl PaymentRequirements {
    /// The way to pay of `parts`, refused when one of them breaks its rule.
    pub(crate) fn new(parts: PaymentRequirementsParts) -> Result<Self, X402Error> {
        if parts.follow_their_rules() {
            Ok(Self(parts))
        } else {
            Err(X402Error::MemberRefused)
        }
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

    /// The data of the scheme, when there is any: the JSON object, with the characters received.
    #[must_use]
    pub fn extra(&self) -> Option<&str> {
        self.0.extra.as_deref()
    }
}
