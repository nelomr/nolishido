// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Plan executor facade: the request of a plan goes to the host of its pack, and its run comes back. For who
//! may pay, a request that is asked to be paid comes back first, and is sent once more with a payment.

mod host_client;
mod payable_run;
mod plan_executor;
mod planned_reply;
#[cfg(test)]
mod written_host;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use nolishido_https_client::RequestError;
pub use payable_run::{PaidRun, PayableRun, UnpaidRequest};
pub use plan_executor::PlanExecutor;
