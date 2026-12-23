// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The lines of an answer as the scenarios compare them: a type of these tests, which they can build.

use nolishido_pack::{AnswerLine, RowsFrom};

/// A line of an answer, with every member the scenarios compare.
#[derive(Debug, PartialEq, Eq)]
pub enum SeenLine {
    Text(String),
    RowsLeftOut {
        shown: usize,
        total: usize,
        from: RowsFrom,
    },
    /// Any other line, as its `Debug` text. No scenario expects one, so it always fails the comparison.
    Other(String),
}

impl From<AnswerLine> for SeenLine {
    fn from(line: AnswerLine) -> Self {
        match line {
            AnswerLine::Text { text, .. } => Self::Text(text),
            AnswerLine::RowsLeftOut {
                shown, total, from, ..
            } => Self::RowsLeftOut { shown, total, from },
            other => Self::Other(format!("{other:?}")),
        }
    }
}

/// The `lines` of an answer, as the scenarios compare them.
pub fn seen_lines(lines: Vec<AnswerLine>) -> Vec<SeenLine> {
    lines.into_iter().map(SeenLine::from).collect()
}
