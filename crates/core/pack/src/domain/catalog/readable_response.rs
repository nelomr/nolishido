// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::text_check::is_plain_character;
use super::value_text::{number_text, push_escapes, room_after};
use super::{PreviewError, ResponseValue};

/// The most bytes of UTF-8 a readable response holds.
const MOST_BYTES: usize = 4_194_304;

/// The spaces before a line, for each level it is inside.
const LEVEL: &str = "  ";

/// `response` as readable JSON.
///
/// # Errors
///
/// [`PreviewError::Limit`] as soon as the text passes the most bytes of a readable response.
pub(crate) fn readable_text(response: &ResponseValue) -> Result<String, PreviewError> {
    let mut readable = ReadableText {
        text: String::new(),
        bytes_left: MOST_BYTES,
    };
    readable.write_value(response, 0)?;
    Ok(readable.text)
}

/// A JSON text with the room it has left. Every function that writes stops with [`PreviewError::Limit`]
/// where there is no room for what comes next.
struct ReadableText {
    text: String,
    bytes_left: usize,
}

impl ReadableText {
    /// Adds `part` to the text, when there is room for the whole of it.
    fn push(&mut self, part: &str) -> Result<(), PreviewError> {
        self.bytes_left = room_after(self.bytes_left, part.len())?;
        self.text.push_str(part);
        Ok(())
    }

    /// Writes `value`, which is inside `level` others. It calls itself once for each level, and the reader
    /// of a response accepts only a few of them.
    fn write_value(&mut self, value: &ResponseValue, level: usize) -> Result<(), PreviewError> {
        match value {
            ResponseValue::Null => self.push("null"),
            ResponseValue::Flag(true) => self.push("true"),
            ResponseValue::Flag(false) => self.push("false"),
            ResponseValue::Number(number) => self.push(&number_text(number)),
            ResponseValue::Text(text) => self.write_text(text),
            ResponseValue::List(items) => {
                self.write_entries(["[", "]"], items.iter().map(|item| (None, item)), level)
            }
            ResponseValue::Object(members) => {
                let entries = members.iter().map(|(name, value)| (Some(name), value));
                self.write_entries(["{", "}"], entries, level)
            }
        }
    }

    /// Writes `entries`, each a value with its name when it has one, in a line each between two brackets,
    /// which are together when there is none.
    fn write_entries<'v>(
        &mut self,
        [opening, closing]: [&str; 2],
        entries: impl ExactSizeIterator<Item = (Option<&'v String>, &'v ResponseValue)>,
        level: usize,
    ) -> Result<(), PreviewError> {
        self.push(opening)?;
        let is_empty = entries.len() == 0;
        let mut separator = "";
        for (name, value) in entries {
            self.push(separator)?;
            separator = ",";
            self.start_line(level + 1)?;
            if let Some(name) = name {
                self.write_text(name)?;
                self.push(": ")?;
            }
            self.write_value(value, level + 1)?;
        }
        if !is_empty {
            self.start_line(level)?;
        }
        self.push(closing)
    }

    fn start_line(&mut self, level: usize) -> Result<(), PreviewError> {
        self.push("\n")?;
        (0..level).try_for_each(|_| self.push(LEVEL))
    }

    /// Writes `text` between quotation marks, with every character that JSON or an answer escapes as an
    /// escape of JSON: nothing in it can end the text, add a line or hide.
    fn write_text(&mut self, text: &str) -> Result<(), PreviewError> {
        self.push("\"")?;
        for character in text.chars() {
            match character {
                '"' => self.push("\\\"")?,
                '\\' => self.push("\\\\")?,
                '\n' => self.push("\\n")?,
                '\t' => self.push("\\t")?,
                _ if is_plain_character(character) => {
                    self.push(character.encode_utf8(&mut [0; 4]))?;
                }
                _ => {
                    let mut escapes = String::new();
                    push_escapes(&mut escapes, character);
                    self.push(&escapes)?;
                }
            }
        }
        self.push("\"")
    }
}
