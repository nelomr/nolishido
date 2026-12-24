// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The run of a plan: its request goes to the host of its pack, and one run comes back.

use nolishido_engine::{NoReply, Plan, Run};
use nolishido_https_client::{GivenHostClient, RequestError};
use nolishido_pack::VerifiedPack;
use nolishido_trust::Clock;

use crate::host_client::HostClient;
use crate::planned_reply::reply_to;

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
}

/// The run of `plan` over `client`, which is asked nothing when the plan was made from other signed bytes than
/// those of `pack`.
async fn run_over(
    client: &impl HostClient,
    plan: Plan,
    pack: &VerifiedPack,
    clock: &(dyn Clock + Sync),
) -> Run {
    let is_in_force = plan.is_from(pack);
    let request = plan.into_request();
    let reply = if is_in_force {
        reply_to(client, &request).await
    } else {
        Err(NoReply::NotSent)
    };
    request.finish(reply, clock.now())
}
