// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Every value that a challenge gives once read, so that a whole challenge can be compared.

use nolishido_x402::{PaymentRequired, PaymentRequirements, X402Error, parse_payment_required};

/// The values of a challenge.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadChallenge {
    pub resource_url: String,
    pub accepts: Vec<ReadEntry>,
}

/// The values of a way to pay.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadEntry {
    pub scheme: String,
    pub network: String,
    pub amount: String,
    pub asset: String,
    pub pay_to: String,
    pub max_timeout_seconds: u32,
    pub asset_transfer_method: Option<String>,
    pub payment_flow: Option<String>,
    pub extra: Option<String>,
}

/// The values of the challenge that `header` carries.
pub fn read(header: &str) -> Result<ReadChallenge, X402Error> {
    parse_payment_required(header).map(|required| ReadChallenge::from(&required))
}

/// What `value` takes from each way to pay of the challenge that `header` carries.
pub fn read_each<T>(
    header: &str,
    value: impl Fn(&PaymentRequirements) -> T,
) -> Result<Vec<T>, X402Error> {
    parse_payment_required(header).map(|required| required.accepts().iter().map(value).collect())
}

impl From<&PaymentRequired> for ReadChallenge {
    fn from(required: &PaymentRequired) -> Self {
        Self {
            resource_url: required.resource_url().to_owned(),
            accepts: required.accepts().iter().map(ReadEntry::from).collect(),
        }
    }
}

impl From<&PaymentRequirements> for ReadEntry {
    fn from(entry: &PaymentRequirements) -> Self {
        Self {
            scheme: entry.scheme().to_owned(),
            network: entry.network().to_owned(),
            amount: entry.amount().as_str().to_owned(),
            asset: entry.asset().to_owned(),
            pay_to: entry.pay_to().to_owned(),
            max_timeout_seconds: entry.max_timeout_seconds(),
            asset_transfer_method: entry.asset_transfer_method().map(str::to_owned),
            payment_flow: entry.payment_flow().map(str::to_owned),
            extra: entry.extra().map(str::to_owned),
        }
    }
}
