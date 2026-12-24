// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! x402 facade: the messages of version 2 of the protocol, as HTTP headers carry them.

mod adapters;
mod domain;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use adapters::{parse_payment_required, parse_settlement_response, write_payment_signature};
pub use domain::{
    Amount, PaymentRequired, PaymentRequirements, PaymentSignature, SettlementResponse, X402Error,
};
