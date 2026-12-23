// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a run ended with and what its receipt holds, in forms that tests compare.

use nolishido_engine::{Answered, Cost, Failure, Outcome, Receipt, Run, Timestamp};
use nolishido_pack::{Answer, AnswerLine};

/// The time at which the runs of these tests end.
pub const END: u64 = 1_900_000_000;

/// The time at which the runs of these tests end, as a run takes it.
pub fn end_time() -> Timestamp {
    Timestamp::new(END)
}

/// What a run ended with.
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// An answer: whether it is a refusal of the type's own rules, and its lines.
    Answer { refused: bool, lines: Vec<String> },
    /// A failure: its code, and the status or the seconds to wait that it holds.
    Failure(&'static str, Option<u32>),
}

impl Ended {
    /// An answer with `lines` that is no refusal.
    pub fn answer(lines: &[String]) -> Self {
        Self::Answer {
            refused: false,
            lines: lines.to_vec(),
        }
    }
}

/// What `run` ended with.
pub fn ended(run: &Run) -> Ended {
    match &run.outcome {
        Outcome::Answered(answered) => Ended::Answer {
            refused: answered.answer().refused,
            lines: lines_of(answered.answer()),
        },
        Outcome::Failed(failure) => Ended::Failure(failure.code(), number_of(*failure)),
        _ => Ended::Failure("an outcome that these tests do not know", None),
    }
}

/// The answer of `run` with what follows its lines; nothing when it failed.
pub fn answered(run: &Run) -> Option<&Answered> {
    match &run.outcome {
        Outcome::Answered(answered) => Some(answered),
        _ => None,
    }
}

/// The text of each line of `answer`.
fn lines_of(answer: &Answer) -> Vec<String> {
    answer
        .lines
        .iter()
        .map(|line| match line {
            AnswerLine::Text { text, .. } => text.clone(),
            other => format!("{other:?}"),
        })
        .collect()
}

fn number_of(failure: Failure) -> Option<u32> {
    match failure {
        Failure::Status { status, .. } => Some(u32::from(status)),
        Failure::TooManyRequests { retry_after, .. } => retry_after,
        _ => None,
    }
}

/// A request of a receipt: its host, its path, whether it gave an answer, and its cost.
pub type ShownRequest<'r> = (&'r str, &'r str, bool, Cost);

/// All that a receipt holds.
#[derive(Debug, PartialEq, Eq)]
pub struct ShownReceipt<'r> {
    pub publisher: &'r str,
    pub pack: &'r str,
    pub version: u64,
    pub type_id: &'r str,
    pub at: u64,
    pub requests: Vec<ShownRequest<'r>>,
}

/// What `receipt` holds.
pub fn shown(receipt: &Receipt) -> ShownReceipt<'_> {
    ShownReceipt {
        publisher: receipt.publisher.as_str(),
        pack: receipt.pack.as_str(),
        version: receipt.version.get(),
        type_id: &receipt.type_id,
        at: receipt.at.get(),
        requests: receipt
            .requests
            .iter()
            .map(|request| {
                (
                    request.host.as_str(),
                    request.path.as_str(),
                    request.succeeded,
                    request.cost,
                )
            })
            .collect(),
    }
}
