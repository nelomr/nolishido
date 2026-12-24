// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The run of a plan by who may pay: its request comes back when its host asks for a payment, and is sent
//! once more with one, or ends its run with none.

use std::fmt;

use nolishido_engine::{HttpReply, NoReply, Plan, PlannedRequest, Run};
use nolishido_pack::VerifiedPack;
use nolishido_trust::Clock;

use crate::host_client::HostClient;
use crate::planned_reply::{PAYMENT_ASKED, PlannedReply, reply_to};

#[cfg(test)]
mod tests;

/// How a plan that is run by who may pay goes on.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub enum PayableRun {
    /// The run ended, as it does for who does not pay.
    Ended(Run),
    /// The host asks for a payment and says its terms.
    PaymentAsked(UnpaidRequest),
}

/// A request that its host answered with 402 and its terms. It can be sent once more, with a payment, by
/// [`PlanExecutor::run_with_payment`](crate::PlanExecutor::run_with_payment), or end its run with none, and
/// either uses it up. To drop it sends nothing, and loses the receipt of the request that left.
///
/// Its `Debug` says its type alone.
///
/// So it cannot be sent with two payments. This does not compile:
///
/// ```compile_fail,E0382
/// use nolishido_pack::VerifiedPack;
/// use nolishido_plan_executor::{PaidRun, PlanExecutor, UnpaidRequest};
/// use nolishido_trust::Clock;
///
/// async fn sent_with_two_payments(
///     executor: &PlanExecutor,
///     unpaid: UnpaidRequest,
///     payments: [&str; 2],
///     pack: &VerifiedPack,
///     clock: &(dyn Clock + Sync),
/// ) -> [PaidRun; 2] {
///     let first = executor.run_with_payment(unpaid, payments[0], pack, clock).await;
///     let second = executor.run_with_payment(unpaid, payments[1], pack, clock).await;
///     [first, second]
/// }
/// ```
///
/// Nor can it end with no payment once it was sent with one. This does not compile either:
///
/// ```compile_fail,E0382
/// use nolishido_engine::Run;
/// use nolishido_pack::VerifiedPack;
/// use nolishido_plan_executor::{PaidRun, PlanExecutor, UnpaidRequest};
/// use nolishido_trust::Clock;
///
/// async fn sent_and_ended_with_no_payment(
///     executor: &PlanExecutor,
///     unpaid: UnpaidRequest,
///     payment: &str,
///     pack: &VerifiedPack,
///     clock: &(dyn Clock + Sync),
/// ) -> (PaidRun, Run) {
///     let paid = executor.run_with_payment(unpaid, payment, pack, clock).await;
///     let unpaid_run = unpaid.into_run(clock);
///     (paid, unpaid_run)
/// }
/// ```
#[must_use]
pub struct UnpaidRequest {
    request: PlannedRequest,
    payment_required: String,
}

impl UnpaidRequest {
    /// The full address that was asked, to compare with the terms. A payment goes to it and to no other.
    #[must_use]
    pub fn address(&self) -> &str {
        self.request.address()
    }

    /// The text of the `payment-required` header of the reply, unchanged and not read: the terms of the host.
    #[must_use]
    pub fn payment_required(&self) -> &str {
        &self.payment_required
    }

    /// Ends the run with no payment, at the time that `clock` says. Nothing is sent.
    #[must_use]
    pub fn into_run(self, clock: &dyn Clock) -> Run {
        let reply = HttpReply::new(PAYMENT_ASKED, Vec::new());
        self.request.finish(Ok(reply), clock.now())
    }
}

impl fmt::Debug for UnpaidRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UnpaidRequest")
            .finish_non_exhaustive()
    }
}

/// The end of a request that was sent once more with a payment, or that was going to be.
///
/// Its `Debug` says at most what that of its run says.
#[must_use]
#[non_exhaustive]
pub struct PaidRun {
    /// The run. Only with the outcome [`Failure::NotSent`](nolishido_engine::Failure::NotSent) is it certain
    /// that the payment did not leave.
    pub run: Run,
    /// The text of the `payment-response` header of the reply, unchanged and not read: what the host says of
    /// the settlement. It can be there with any outcome of a request that left.
    pub payment_response: Option<String>,
}

impl fmt::Debug for PaidRun {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaidRun")
            .field("run", &self.run)
            .finish_non_exhaustive()
    }
}

/// How `plan` goes on over `client`, which is asked once and with no payment.
pub(crate) async fn payable_run_over(
    client: &impl HostClient,
    plan: Plan,
    pack: &VerifiedPack,
    clock: &(dyn Clock + Sync),
) -> PayableRun {
    let request = plan.into_request();
    let given = reply_in_force(client, &request, None, pack).await;
    match given.payment_required {
        Some(payment_required) => PayableRun::PaymentAsked(UnpaidRequest {
            request,
            payment_required,
        }),
        None => PayableRun::Ended(request.finish(given.reply, clock.now())),
    }
}

/// The end of `unpaid`, whose request is sent once more over `client`, with `payment`. New terms are not given.
pub(crate) async fn paid_run_over(
    client: &impl HostClient,
    unpaid: UnpaidRequest,
    payment: &str,
    pack: &VerifiedPack,
    clock: &(dyn Clock + Sync),
) -> PaidRun {
    let request = unpaid.request;
    let given = reply_in_force(client, &request, Some(payment), pack).await;
    PaidRun {
        run: request.finish_paid(given.reply, clock.now()),
        payment_response: given.payment_response,
    }
}

/// What the host of `request` gives over `client`, which is asked nothing when the plan of the request was made
/// from other signed bytes than those of `pack`.
async fn reply_in_force(
    client: &impl HostClient,
    request: &PlannedRequest,
    payment: Option<&str>,
    pack: &VerifiedPack,
) -> PlannedReply {
    if request.is_from(pack) {
        reply_to(client, request, payment).await
    } else {
        PlannedReply::none(NoReply::NotSent)
    }
}
