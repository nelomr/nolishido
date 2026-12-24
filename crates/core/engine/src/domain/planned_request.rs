// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;
use std::sync::Arc;

use nolishido_pack::{AnswerRequest, VerifiedPack, render_answer};
use nolishido_trust::{ApiHost, Timestamp};

use super::{Answered, Cost, Failure, HttpReply, NoReply, Outcome, Receipt, Run, SentRequest};

/// The one request of a [`Plan`](crate::Plan), which the plan showed: a `GET` with no body.
///
/// Its `Debug` says its type alone. It cannot be copied: whoever sends it takes it, and others can look at
/// it.
///
/// ```
/// use nolishido_engine::PlannedRequest;
///
/// fn address_of(request: &PlannedRequest) -> &str {
///     request.address()
/// }
/// ```
///
/// This does not compile:
///
/// ```compile_fail,E0599
/// use nolishido_engine::PlannedRequest;
///
/// fn two_of(request: PlannedRequest) -> [PlannedRequest; 2] {
///     [request.clone(), request]
/// }
/// ```
#[must_use]
pub struct PlannedRequest {
    pub(super) address: String,
    /// The path of the address, with no query.
    pub(super) path: String,
    pub(super) pack: Arc<VerifiedPack>,
    pub(super) type_id: String,
    pub(super) language: String,
    pub(super) given: BTreeMap<String, String>,
}

impl PlannedRequest {
    /// The full address to ask, with its host.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The host of the address: the only one that the request may go to.
    #[must_use]
    pub fn host(&self) -> &ApiHost {
        self.pack.api_host()
    }

    /// Whether the plan of this request was made from `pack`, as [`Plan::is_from`](crate::Plan::is_from).
    #[must_use]
    pub fn is_from(&self, pack: &VerifiedPack) -> bool {
        self.pack.is_same_as(pack)
    }

    /// Ends the run of this request, which was sent at most once and with no payment, with its `reply`, or with
    /// why there is none, at the time `at`, which nobody checks here. It uses the request up:
    ///
    /// ```
    /// use nolishido_engine::{HttpReply, NoReply, PlannedRequest, Run, Timestamp};
    ///
    /// fn run_of(request: PlannedRequest, reply: Result<HttpReply, NoReply>, now: Timestamp) -> Run {
    ///     request.finish(reply, now)
    /// }
    /// ```
    ///
    /// So this does not compile:
    ///
    /// ```compile_fail,E0382
    /// use nolishido_engine::{HttpReply, PlannedRequest, Run, Timestamp};
    ///
    /// fn runs_of(request: PlannedRequest, replies: [HttpReply; 2], now: Timestamp) -> [Run; 2] {
    ///     let [first, second] = replies;
    ///     [request.finish(Ok(first), now), request.finish(Ok(second), now)]
    /// }
    /// ```
    ///
    /// The reply has no link to the request it answers: whoever sends several keeps each with its own.
    #[must_use]
    pub fn finish(self, reply: Result<HttpReply, NoReply>, at: Timestamp) -> Run {
        self.ended(Vec::new(), Cost::NoCharge, reply, at)
    }

    /// Ends the run of this request, which was sent once with no payment and was asked to be paid, and then
    /// once with one, whose reply is `reply`, or why there is none. When the payment never left, that is
    /// [`NoReply::NotSent`]. As with [`Self::finish`], nobody checks `at` here, and the request is used up.
    #[must_use]
    pub fn finish_paid(self, reply: Result<HttpReply, NoReply>, at: Timestamp) -> Run {
        let unpaid = self.sent(false, Cost::NoCharge);
        self.ended(vec![unpaid], Cost::PaymentSent, reply, at)
    }

    /// The run of this request, whose last sending has `reply` and `cost`, after those of `requests`.
    fn ended(
        self,
        mut requests: Vec<SentRequest>,
        cost: Cost,
        reply: Result<HttpReply, NoReply>,
        at: Timestamp,
    ) -> Run {
        let outcome = match self.answered(reply) {
            Ok(answered) => Outcome::Answered(answered),
            Err(failure) => Outcome::Failed(failure),
        };
        if !matches!(outcome, Outcome::Failed(Failure::NotSent)) {
            let succeeded = matches!(outcome, Outcome::Answered(_));
            requests.push(self.sent(succeeded, cost));
        }
        let receipt = self.into_receipt(requests, at);
        Run { outcome, receipt }
    }

    /// The answer that `reply` gives to this request.
    fn answered(&self, reply: Result<HttpReply, NoReply>) -> Result<Answered, Failure> {
        let response = reply.map_err(Failure::of_no_reply)?.into_response()?;
        let request = AnswerRequest::new(&self.type_id, &self.language, &self.given, &response);
        let answer = render_answer(self.pack.catalog(), &request)
            .map_err(|error| Failure::of_response(&error))?;
        Ok(Answered::new(answer, response))
    }

    /// One sending of this request, as a receipt lists it.
    fn sent(&self, succeeded: bool, cost: Cost) -> SentRequest {
        SentRequest {
            host: self.pack.api_host().clone(),
            path: self.path.clone(),
            succeeded,
            cost,
        }
    }

    /// The receipt of the run of this request, which sent `requests` and ended at `at`.
    fn into_receipt(self, requests: Vec<SentRequest>, at: Timestamp) -> Receipt {
        Receipt {
            publisher: self.pack.publisher().clone(),
            pack: self.pack.id().clone(),
            version: self.pack.version(),
            type_id: self.type_id,
            at,
            requests,
        }
    }
}

impl std::fmt::Debug for PlannedRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlannedRequest")
            .finish_non_exhaustive()
    }
}
