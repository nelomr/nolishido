// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Engine facade: the guard that a text of a person passes before anything reads it, and the plan of a
//! question, which a person sees before anything is sent, with the run that ends it and its receipt.

mod domain;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use domain::{
    AdmittedText, Answered, Cost, Detail, Engine, Failure, HttpReply, InputGuard, LeftOutInput,
    NoReply, Outcome, Plan, PlanRefusal, PlanRequest, PlannedInput, PlannedRequest, Receipt, Run,
    SecretDetector, SentRequest, TextRefusal, ValueCheck,
};
pub use nolishido_trust::{ApiHost, ModuleId, PackId, PublisherId, Timestamp, Version};
