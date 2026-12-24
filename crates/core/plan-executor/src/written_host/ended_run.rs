// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A run in a form that tests compare.

use nolishido_engine::{Cost, Failure, Outcome, Run};
use nolishido_pack::AnswerLine;

/// The lines of an answer; or the code of a failure, with the status or the seconds to wait that it holds.
pub(crate) type Ended = Result<Vec<String>, (&'static str, Option<u32>)>;

/// A request of a receipt: its host, its path, whether it succeeded, and what it cost.
pub(crate) type ListedRequest = (String, String, bool, Cost);

/// A run in a form that tests compare.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct EndedRun {
    pub(crate) outcome: Ended,
    /// The version of the pack in the receipt.
    pub(crate) version: u64,
    /// The time of the receipt.
    pub(crate) at: u64,
    pub(crate) requests: Vec<ListedRequest>,
}

impl EndedRun {
    /// What `run` ended with and what its receipt lists.
    pub(crate) fn of(run: &Run) -> Self {
        Self {
            outcome: match &run.outcome {
                Outcome::Answered(answered) => {
                    Ok(answered.answer().lines.iter().map(text_of).collect())
                }
                Outcome::Failed(failure) => Err((failure.code(), number_of(*failure))),
                _ => Err(("an outcome that these tests do not know", None)),
            },
            version: run.receipt.version.get(),
            at: run.receipt.at.get(),
            requests: run
                .receipt
                .requests
                .iter()
                .map(|request| {
                    (
                        request.host.as_str().to_owned(),
                        request.path.clone(),
                        request.succeeded,
                        request.cost,
                    )
                })
                .collect(),
        }
    }
}

fn text_of(line: &AnswerLine) -> String {
    match line {
        AnswerLine::Text { text, .. } => text.clone(),
        other => format!("{other:?}"),
    }
}

fn number_of(failure: Failure) -> Option<u32> {
    match failure {
        Failure::Status { status, .. } => Some(u32::from(status)),
        Failure::TooManyRequests { retry_after, .. } => retry_after,
        _ => None,
    }
}
