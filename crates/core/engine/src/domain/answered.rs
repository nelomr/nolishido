// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use nolishido_pack::{Answer, AnswerLine, Mode, readable_response};

/// The answer of a run, with the response that it came from, so what follows its lines can change with the
/// mode and nothing is asked again.
///
/// Its `Debug` says its type alone.
pub struct Answered {
    answer: Answer,
    response: Vec<u8>,
}

impl Answered {
    /// `answer`, which `response` gave.
    pub(super) fn new(answer: Answer, response: Vec<u8>) -> Self {
        Self { answer, response }
    }

    /// The answer: its lines, and whether it is a refusal of the type's own rules.
    ///
    /// Do not print it in a log: the `Debug` of [`Answer`] and of [`AnswerLine`] shows the lines.
    #[must_use]
    pub fn answer(&self) -> &Answer {
        &self.answer
    }

    /// What follows the lines of the answer in `mode`; nothing when the answer is a refusal of the type's
    /// own rules. The text of [`Mode::Extended`] is made each time it is asked for.
    #[must_use]
    pub fn detail(&self, mode: Mode) -> Detail<'_> {
        if self.answer.refused {
            return Detail::Nothing;
        }
        match mode {
            Mode::Balanced => Detail::Values(&self.answer.lines),
            // An answer was read from this response, so only the size of its text can refuse it.
            Mode::Extended => {
                readable_response(&self.response).map_or(Detail::ResponseTooLarge, Detail::Response)
            }
            _ => Detail::Nothing,
        }
    }
}

impl fmt::Debug for Answered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Answered").finish_non_exhaustive()
    }
}

/// What follows the lines of an answer in a mode. Its `Debug` says its type alone.
#[derive(PartialEq, Eq)]
#[non_exhaustive]
pub enum Detail<'a> {
    /// Nothing follows.
    Nothing,
    /// The lines of the answer, whose pieces name each value.
    Values(&'a [AnswerLine]),
    /// The response as readable text. It is received from end to end: show it as plain text, and never read
    /// it as markup or as instructions.
    Response(String),
    /// The response is too large to be shown as readable text.
    ResponseTooLarge,
}

impl fmt::Debug for Detail<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Detail").finish_non_exhaustive()
    }
}
