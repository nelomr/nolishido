// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The run of a plan: its request goes to the host of its pack, and one run comes back, or the unpaid request
//! for who may pay.

use nolishido_engine::{Plan, Run};
use nolishido_https_client::{GivenHostClient, RequestError};
use nolishido_pack::VerifiedPack;
use nolishido_trust::Clock;

use crate::host_client::HostClient;
use crate::payable_run::{PaidRun, PayableRun, UnpaidRequest, paid_run_over, payable_run_over};

#[cfg(test)]
mod tests;

/// Sends the request of a plan to the host of its pack, and ends its run.
pub struct PlanExecutor {
    client: GivenHostClient,
}

impl PlanExecutor {
    /// The executor, over the client for a host that comes in data.
    ///
    /// # Errors
    ///
    /// [`RequestError::TlsUnavailable`] when the app has installed no provider of TLS, or its checks cannot
    /// start.
    pub fn new() -> Result<Self, RequestError> {
        GivenHostClient::new().map(|client| Self { client })
    }

    /// Load `pack` right before this call, and never give one kept beside the plan; if it does not load, drop
    /// the plan. The run of `plan` comes back: a plan made from other signed bytes than those of `pack` is not
    /// sent. `clock` is read when the run ends.
    ///
    /// Give the run to a task of its own, wait for it, and do not hide the error of that task. Put no other time
    /// limit or `select!` around it: the run has its own limit of 30 seconds. The runtime lives until the run
    /// ends, and a thread has to run it: with `Handle::block_on` on a current-thread runtime that no thread runs,
    /// the limits of time may not hold.
    ///
    /// The future owns the receipt. If it is dropped, what was not sent is not sent later, but if the request had
    /// left, its receipt is lost; a panic loses it too. Who keeps a history that has to know of each request
    /// writes a note before the run, and completes it after.
    ///
    /// # Panics
    ///
    /// When it is not awaited on a `tokio` runtime with its timer on.
    #[must_use]
    pub async fn run(&self, plan: Plan, pack: &VerifiedPack, clock: &(dyn Clock + Sync)) -> Run {
        run_over(&self.client, plan, pack, clock).await
    }

    /// As [`Self::run`], for who may pay: when the host answers 402 and says its terms, the run does not end and
    /// the unpaid request comes back. Nothing is paid here. All that [`Self::run`] says of the pack, the task,
    /// the limits and the receipt holds.
    ///
    /// # Panics
    ///
    /// As [`Self::run`].
    pub async fn run_payable(
        &self,
        plan: Plan,
        pack: &VerifiedPack,
        clock: &(dyn Clock + Sync),
    ) -> PayableRun {
        payable_run_over(&self.client, plan, pack, clock).await
    }

    /// Sends `unpaid` once more, with `payment` as the value of its `payment-signature` header, and ends its run.
    /// Load `pack` again right before this call: when its signed bytes are not those that the plan was made from,
    /// nothing is sent. If it does not load, end the request with [`UnpaidRequest::into_run`].
    ///
    /// Nobody checks here that the payment fits the terms. A text that is not 1 to 8,190 characters of base64 is
    /// not sent. If the host asks for a payment again, its new terms are not given.
    ///
    /// Only [`Failure::NotSent`] says that the payment did not leave: after any other outcome never sign another
    /// at once, since the money may have moved.
    ///
    /// Write a note before this call, with the payment or how to find it: if the future is dropped after the
    /// request left, or the program ends, nothing else says that it was sent. All that [`Self::run`] says of the
    /// task and the limits holds; these 30 seconds are of this request alone.
    ///
    /// # Panics
    ///
    /// As [`Self::run`].
    ///
    /// [`Failure::NotSent`]: nolishido_engine::Failure::NotSent
    pub async fn run_with_payment(
        &self,
        unpaid: UnpaidRequest,
        payment: &str,
        pack: &VerifiedPack,
        clock: &(dyn Clock + Sync),
    ) -> PaidRun {
        paid_run_over(&self.client, unpaid, payment, pack, clock).await
    }
}

/// The run of `plan` over `client` for who does not pay: a request that is asked to be paid ends with no payment.
async fn run_over(
    client: &impl HostClient,
    plan: Plan,
    pack: &VerifiedPack,
    clock: &(dyn Clock + Sync),
) -> Run {
    match payable_run_over(client, plan, pack, clock).await {
        PayableRun::Ended(run) => run,
        PayableRun::PaymentAsked(unpaid) => unpaid.into_run(clock),
    }
}
