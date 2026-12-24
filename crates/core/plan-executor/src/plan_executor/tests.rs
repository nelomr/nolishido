// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What is asked, the pack in force, the time of a run, and the rules of the real client. Each run goes over
//! a host that the test writes, but for the last two tests: they use the real client and the lookup of the
//! system, for names of this computer only.

use std::time::Duration;

use nolishido_engine::{Cost, Plan};
use nolishido_pack::VerifiedPack;

use super::{PlanExecutor, run_over};
use crate::RequestError;
use crate::host_client::HostClient;
use crate::written_host::{
    EndedRun, WrittenClock, WrittenHost, WrittenReply, central_loans_of, on_runtime, planned,
    recorded_loans, sample_pack, sample_pack_of_this_computer, sample_pack_of_version_2,
    sample_pack_signed_again,
};

/// The time at which the runs of these tests end.
const END: u64 = 1_900_000_000;

impl WrittenHost {
    /// How `plan` ends when it is run over this host, with `pack` as the one just loaded.
    pub(crate) fn ended_run(
        &self,
        plan: Plan,
        pack: &VerifiedPack,
        clock: &WrittenClock,
    ) -> EndedRun {
        EndedRun::of(&on_runtime(run_over(self, plan, pack, clock)))
    }

    /// How the plan for the loans at the branch `central` ends over this host, at the time [`END`], with its
    /// own pack.
    pub(crate) fn ended_run_of_central_loans(&self) -> EndedRun {
        let pack = sample_pack();
        self.ended_run(central_loans_of(&pack), &pack, &WrittenClock::at(END))
    }
}

/// The host that gives the recorded response of two loans.
fn host_with_loans() -> WrittenHost {
    WrittenHost::new(Ok(WrittenReply::json(Ok(recorded_loans().response))))
}

#[test]
fn from_a_plan_to_an_answer() {
    let run = host_with_loans().ended_run_of_central_loans();

    assert_eq!(
        run,
        EndedRun {
            outcome: Ok(recorded_loans().lines),
            version: 1,
            at: END,
            requests: vec![(
                "api.example.org".to_owned(),
                "/v1/branches/central/loans".to_owned(),
                true,
                Cost::NoCharge
            )],
        }
    );
}

#[test]
fn what_is_asked_is_what_the_plan_showed() {
    let pack = sample_pack();
    let plan = planned(&pack, "copy-status", &[("copy", "QA76.north")]);
    assert_eq!(
        plan.address(),
        "https://api.example.org/v1/copies?code=QA76&shelf=north",
        "the address that the plan shows"
    );
    let host = WrittenHost::new(Ok(WrittenReply {
        status: 500,
        content_type: None,
        retry_after: None,
        body: Ok(vec![]),
    }));

    let run = host.ended_run(plan, &pack, &WrittenClock::at(END));

    let asked: Vec<(String, String)> = host
        .asked()
        .into_iter()
        .map(|asked| (asked.host, asked.path))
        .collect();
    assert_eq!(
        (asked, run.outcome),
        (
            vec![(
                "api.example.org".to_owned(),
                "/v1/copies?code=QA76&shelf=north".to_owned()
            )],
            Err(("Run.Status", Some(500)))
        ),
        "each host and path that was asked, and the outcome"
    );
}

#[test]
fn pack_updated_or_signed_again_while_the_plan_waited() {
    let planned_from = sample_pack();
    let packs_in_force = [
        ("signed again", sample_pack_signed_again()),
        ("version 2", sample_pack_of_version_2()),
    ];

    for (case, in_force) in packs_in_force {
        let host = host_with_loans();

        let run = host.ended_run(
            central_loans_of(&planned_from),
            &in_force,
            &WrittenClock::at(END),
        );

        assert_eq!(
            (host.asked(), run),
            (
                vec![],
                EndedRun {
                    outcome: Err(("Run.NotSent", None)),
                    version: 1,
                    at: END,
                    requests: vec![],
                }
            ),
            "what was asked, and the run, with the pack in force: {case}"
        );
    }
}

#[test]
fn pack_loaded_again_with_nothing_changed() {
    let plan = central_loans_of(&sample_pack());
    let loaded_again = sample_pack();
    let host = host_with_loans();

    let run = host.ended_run(plan, &loaded_again, &WrittenClock::at(END));

    assert_eq!(
        (host.asked().len(), run.outcome),
        (1, Ok(recorded_loans().lines)),
        "how often the host was asked, and the outcome"
    );
}

#[test]
fn limit_that_a_host_is_asked_with() {
    let host = host_with_loans();

    host.ended_run_of_central_loans();

    let limits: Vec<Duration> = host
        .asked()
        .into_iter()
        .map(|asked| asked.time_limit)
        .collect();
    assert_eq!(limits, [Duration::from_secs(30)]);
}

#[test]
fn time_of_the_receipt() {
    let pack = sample_pack();
    let clock = WrittenClock::at(1_900_000_000);
    let host = host_with_loans().setting(&clock, 1_900_000_007);

    let run = host.ended_run(central_loans_of(&pack), &pack, &clock);

    assert_eq!(
        (run.at, run.outcome),
        (1_900_000_007, Ok(recorded_loans().lines)),
        "the time of the receipt, and the outcome"
    );
}

#[test]
fn pack_whose_host_is_this_computer() {
    let pack = sample_pack_of_this_computer();
    let plan = central_loans_of(&pack);

    let run = on_runtime(async {
        let executor = PlanExecutor::new().expect("an executor");
        executor.run(plan, &pack, &WrittenClock::at(END)).await
    });

    assert_eq!(
        EndedRun::of(&run),
        EndedRun {
            outcome: Err(("Run.NotSent", None)),
            version: 1,
            at: END,
            requests: vec![],
        }
    );
}

#[test]
fn client_that_an_executor_holds() {
    let status = on_runtime(async {
        let executor = PlanExecutor::new().expect("an executor");
        let limit = Duration::from_secs(30);
        let reply = HostClient::get(&executor.client, "localhost", "/v1/copies", None, limit).await;
        reply.map(|reply| reply.status())
    });

    assert_eq!(status, Err(RequestError::HostNotPublic));
}
