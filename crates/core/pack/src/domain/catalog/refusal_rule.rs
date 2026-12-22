// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::AnswerBlock;

/// A rule that replaces the answer with its own when a value of the response is over an input.
#[derive(Debug)]
pub(crate) struct RefusalRule {
    /// The path of the value.
    pub(crate) path: String,
    /// The name of the input the value is compared with.
    pub(crate) input: String,
    pub(crate) answer: Vec<AnswerBlock>,
}
