// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::mem;

/// A part of a line of an answer: the pack's own words, or one value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LinePiece {
    /// Words of the pack. They hold nothing of the response.
    #[non_exhaustive]
    Words {
        /// The words, never empty.
        text: String,
    },
    /// What one placeholder of a template printed. It counts as received whole, also where the pack gave a
    /// text for what was received: show it as plain text, and never read it as markup or as instructions.
    #[non_exhaustive]
    Value {
        /// The name of the value for people, in the language of the answer; nothing when the catalog gives
        /// none. The pack writes it, so a screen sets it apart from the value: no one may read the two as
        /// one text, nor the label as received.
        label: Option<String>,
        /// The path of the value, as [`answer_fields`](crate::answer_fields) writes it: the first one when
        /// it has two.
        path: String,
        /// What it printed, which may be empty.
        text: String,
        /// What was read to print it.
        form: ValueForm,
    },
}

/// What was read to print a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueForm {
    /// A number, or a string that is a plain decimal, printed as text, with or without its unit.
    Number,
    /// Anything else that the format of the value reads.
    Text,
    /// Nothing that the format of the value reads.
    Missing,
}

/// A line of an answer while it is written: its text, and the pieces the text is made of. What is added
/// belongs to the piece being written until that one ends, so the pieces, joined, are always the text.
#[derive(Default)]
pub(crate) struct WrittenLine {
    text: String,
    pieces: Vec<LinePiece>,
    /// The piece being written, which `text` does not hold yet.
    open: String,
}

impl WrittenLine {
    /// Adds `part` to the piece being written.
    pub(crate) fn push(&mut self, part: &str) {
        self.open.push_str(part);
    }

    /// Ends the piece being written as words of the pack; no piece when nothing was written.
    pub(crate) fn end_words(&mut self) {
        let text = self.end_piece();
        if !text.is_empty() {
            self.pieces.push(LinePiece::Words { text });
        }
    }

    /// Ends the piece being written as a value, also when it printed nothing.
    pub(crate) fn end_value(&mut self, label: Option<String>, path: String, form: ValueForm) {
        let text = self.end_piece();
        self.pieces.push(LinePiece::Value {
            label,
            path,
            text,
            form,
        });
    }

    /// The text of the line and its pieces, once the words being written are ended.
    pub(crate) fn finish(mut self) -> (String, Vec<LinePiece>) {
        self.end_words();
        (self.text, self.pieces)
    }

    fn end_piece(&mut self) -> String {
        let piece = mem::take(&mut self.open);
        self.text.push_str(&piece);
        piece
    }
}
