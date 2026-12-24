// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{Answered, Failure, Receipt};

/// How the request of a plan ended: one outcome and one receipt.
#[derive(Debug)]
#[non_exhaustive]
pub struct Run {
    /// The answer, or why there is none.
    pub outcome: Outcome,
    /// What was asked, and whether a payment went with it.
    pub receipt: Receipt,
}

/// An answer, or why there is none.
#[derive(Debug)]
#[non_exhaustive]
pub enum Outcome {
    /// The reply gave an answer, which may be a refusal of the type's own rules.
    Answered(Answered),
    /// There is no answer.
    Failed(Failure),
}
