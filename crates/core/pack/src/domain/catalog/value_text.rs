// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt::Write;
use std::{iter, mem};

use super::answer_fields::field_path;
use super::decimal_comparison::PlainDecimal;
use super::line_pieces::WrittenLine;
use super::text_check::is_plain_character;
use super::{
    CatalogParts, LanguageText, LinePiece, NameTable, PreviewError, ResponseNumber, ResponseValue,
    Template, TemplateValue, ValueForm, ValueFormat,
};

/// What an answer prints, with the room it has left. There is one for the whole of an answer, and
/// nothing gives it room again, so the limits hold over all its lines.
pub(crate) struct BoundedText {
    /// The line being written.
    line: WrittenLine,
    values_left: usize,
    bytes_left: usize,
}

impl BoundedText {
    /// A text with room for `most_values` printed values and `most_bytes` of UTF-8.
    pub(crate) fn new(most_values: usize, most_bytes: usize) -> Self {
        Self {
            line: WrittenLine::default(),
            values_left: most_values,
            bytes_left: most_bytes,
        }
    }

    /// Counts one more value.
    fn count_value(&mut self) -> Result<(), PreviewError> {
        self.values_left = room_after(self.values_left, 1)?;
        Ok(())
    }

    /// Adds `part` to the line, when there is room for the whole of it.
    fn push(&mut self, part: &str) -> Result<(), PreviewError> {
        self.bytes_left = room_after(self.bytes_left, part.len())?;
        self.line.push(part);
        Ok(())
    }
}

/// The room left of `room` once `used` is taken; [`PreviewError::Limit`] when it does not fit.
pub(super) fn room_after(room: usize, used: usize) -> Result<usize, PreviewError> {
    room.checked_sub(used).ok_or(PreviewError::Limit)
}

/// Where the values of a template are printed.
#[derive(Clone, Copy)]
pub(crate) enum PrintedIn<'a> {
    /// A line of a block that is printed once: each value is a piece of it.
    Line,
    /// The line of a row of the list at this path: each value is a piece of it.
    Row(&'a str),
    /// A group, whose values are all in the piece of the group.
    Group,
}

/// Prints the values of a response in one language, with the words and the tables of a catalog, on the
/// lines of one answer. Every function that prints stops with [`PreviewError::Limit`] where the answer
/// has no room left.
///
/// The words, the units and the table texts are the pack's and print unchanged; what was received is
/// escaped last and never read again as a template.
pub(crate) struct ValuePrinter<'a> {
    catalog: &'a CatalogParts,
    language: &'a str,
    text: BoundedText,
}

impl<'a> ValuePrinter<'a> {
    /// The printer of an answer in `language`, one of those the catalog declares, as it spells it.
    pub(crate) fn new(catalog: &'a CatalogParts, language: &'a str, text: BoundedText) -> Self {
        Self {
            catalog,
            language,
            text,
        }
    }

    /// The text of the line printed so far and its pieces; the next one starts empty.
    pub(crate) fn take_line(&mut self) -> (String, Vec<LinePiece>) {
        mem::take(&mut self.text.line).finish()
    }

    /// Prints `template`, read once from the left, each placeholder replaced by its value in `source`.
    pub(crate) fn print_template(
        &mut self,
        template: &Template,
        source: &ResponseValue,
        printed_in: PrintedIn<'_>,
    ) -> Result<(), PreviewError> {
        let (before, placeholders) = template_parts(self.in_language(&template.text));
        self.text.push(before)?;
        for (name, after) in placeholders {
            if let Some(value) = template.values.get(name) {
                self.print_value(value, source, printed_in)?;
            }
            self.text.push(after)?;
        }
        Ok(())
    }

    /// Prints what starts the line of a row.
    pub(crate) fn print_row_mark(&mut self) -> Result<(), PreviewError> {
        self.text.push("- ")
    }

    /// Prints the word `id`.
    pub(crate) fn print_word(&mut self, id: &str) -> Result<(), PreviewError> {
        self.text.push(self.word(id))
    }

    /// Prints a `text` of the pack.
    pub(crate) fn print_language_text(&mut self, text: &LanguageText) -> Result<(), PreviewError> {
        self.text.push(self.in_language(text))
    }

    /// The word `id`. A checked catalog declares every word an answer names, so none is missing.
    fn word(&self, id: &str) -> &'a str {
        self.catalog
            .words
            .get(id)
            .map_or("", |word| self.in_language(word))
    }

    /// `text` in the language of this printer. A checked catalog gives every text in each language.
    fn in_language<'t>(&self, text: &'t LanguageText) -> &'t str {
        text.get(self.language).map_or("", String::as_str)
    }

    /// Prints `value`, as a piece of the line unless it is in a group.
    fn print_value(
        &mut self,
        value: &TemplateValue,
        source: &ResponseValue,
        printed_in: PrintedIn<'_>,
    ) -> Result<(), PreviewError> {
        let rows = match printed_in {
            PrintedIn::Group => return self.print_first_read(value, source).map(drop),
            PrintedIn::Line => None,
            PrintedIn::Row(path) => Some(path),
        };
        self.text.line.end_words();
        let form = self.print_first_read(value, source)?;
        let label = value.label.as_ref().map(|label| self.in_language(label));
        self.text.line.end_value(
            label.map(str::to_owned),
            field_path(rows, &value.path),
            form,
        );
        Ok(())
    }

    /// Prints the first member of `value` that its format reads, else the word for the last one, and says
    /// the form of what it read.
    fn print_first_read(
        &mut self,
        value: &TemplateValue,
        source: &ResponseValue,
    ) -> Result<ValueForm, PreviewError> {
        self.text.count_value()?;
        let mut last_read = None;
        for path in iter::once(&value.path).chain(&value.second_path) {
            last_read = member_at(source, path);
            if let Some(member) = last_read
                && self.print_member(&value.format, member, source)?
            {
                return Ok(form_of(&value.format, member));
            }
        }
        self.print_word(missing_word(value, last_read))?;
        Ok(ValueForm::Missing)
    }

    /// Prints `member` as `format` and says whether it did: a member of a type the format does not read
    /// prints nothing.
    fn print_member(
        &mut self,
        format: &ValueFormat,
        member: &ResponseValue,
        source: &ResponseValue,
    ) -> Result<bool, PreviewError> {
        match (format, member) {
            (ValueFormat::Text { unit }, ResponseValue::Text(received)) => {
                self.print_with_unit(&escaped(received), unit.as_deref())
            }
            (ValueFormat::Text { unit }, ResponseValue::Number(number)) => {
                self.print_with_unit(&number_text(number), unit.as_deref())
            }
            (ValueFormat::Flag, ResponseValue::Flag(is_on)) => {
                self.print_word(if *is_on { "yes" } else { "no" })
            }
            (ValueFormat::Words { table }, ResponseValue::Text(received)) => {
                self.print_enum(table.as_deref(), received)
            }
            (ValueFormat::Name(table), ResponseValue::Text(received)) => {
                self.print_name(table, received)
            }
            (ValueFormat::List(table), ResponseValue::List(items)) => {
                self.print_list(table.as_ref(), items)
            }
            (ValueFormat::Group(_), ResponseValue::Null) => return Ok(false),
            (ValueFormat::Group(template), _) => {
                self.print_template(template, source, PrintedIn::Group)
            }
            _ => return Ok(false),
        }?;
        Ok(true)
    }

    fn print_with_unit(&mut self, text: &str, unit: Option<&str>) -> Result<(), PreviewError> {
        self.text.push(text)?;
        unit.map_or(Ok(()), |unit| self.print_word(unit))
    }

    /// Prints the text of `table` for `received`, else `received` with spaces for `_`.
    fn print_enum(&mut self, table: Option<&str>, received: &str) -> Result<(), PreviewError> {
        match table.and_then(|table| self.table_text(table, received)) {
            Some(text) => self.text.push(text),
            None => self.text.push(&escaped(&received.replace('_', " "))),
        }
    }

    /// Prints the text of `table` for `received`, or for its part before the character of the table
    /// followed by the rest; else `received`.
    fn print_name(&mut self, table: &NameTable, received: &str) -> Result<(), PreviewError> {
        let key = table
            .before
            .as_ref()
            .and_then(|before| received.split(before.as_str()).next())
            .unwrap_or(received);
        let Some(text) = self.table_text(&table.id, key) else {
            return self.text.push(&escaped(received));
        };
        self.text.push(text)?;
        let rest = received.strip_prefix(key).unwrap_or_default();
        self.text.push(&escaped(rest))
    }

    /// Prints the `items` joined by the separator, or the word for an empty list.
    fn print_list(
        &mut self,
        table: Option<&NameTable>,
        items: &[ResponseValue],
    ) -> Result<(), PreviewError> {
        let Some((first, others)) = items.split_first() else {
            return self.print_word("none");
        };
        self.print_item(table, first)?;
        for item in others {
            self.print_word("list_separator")?;
            self.print_item(table, item)?;
        }
        Ok(())
    }

    /// Prints an item of a list: a list of its own, a name when there is a `table`, else a text.
    fn print_item(
        &mut self,
        table: Option<&NameTable>,
        item: &ResponseValue,
    ) -> Result<(), PreviewError> {
        match (item, table) {
            (ResponseValue::List(items), _) => self.print_list(table, items),
            (ResponseValue::Text(received), Some(table)) => self.print_name(table, received),
            (ResponseValue::Text(received), None) => self.text.push(&escaped(received)),
            (ResponseValue::Number(number), None) => self.text.push(&number_text(number)),
            _ => self.print_word("not_available"),
        }
    }

    fn table_text(&self, table: &str, key: &str) -> Option<&'a str> {
        let text = self.catalog.tables.get(table)?.get(key)?;
        Some(self.in_language(text))
    }
}

/// The form of a `member` that `format` reads.
fn form_of(format: &ValueFormat, member: &ResponseValue) -> ValueForm {
    match (format, member) {
        (ValueFormat::Text { .. }, ResponseValue::Number(_)) => ValueForm::Number,
        (ValueFormat::Text { .. }, ResponseValue::Text(received))
            if PlainDecimal::read(received).is_some() =>
        {
            ValueForm::Number
        }
        _ => ValueForm::Text,
    }
}

/// The id of the word for a `member` that did not print: the one of `value` for `null`, if it names
/// one.
fn missing_word<'v>(value: &'v TemplateValue, member: Option<&ResponseValue>) -> &'v str {
    match (member, &value.null_word) {
        (Some(ResponseValue::Null), Some(word)) => word,
        _ => "not_available",
    }
}

/// The text before the first placeholder of the template `text`, then the name of each placeholder
/// with the text that follows it, from the left. A checked template has no other braces.
pub(crate) fn template_parts(text: &str) -> (&str, impl Iterator<Item = (&str, &str)>) {
    let mut pieces = text.split('{');
    let before = pieces.next().unwrap_or_default();
    (before, pieces.filter_map(|piece| piece.split_once('}')))
}

/// The member of `source` at `path`, which is `.` for `source` itself; nothing when a name is absent
/// or the path goes through anything but an object.
pub(crate) fn member_at<'r>(source: &'r ResponseValue, path: &str) -> Option<&'r ResponseValue> {
    if path == "." {
        return Some(source);
    }
    path.split('.')
        .try_fold(source, |holder, name| match holder {
            ResponseValue::Object(members) => members.get(name),
            _ => None,
        })
}

/// The digits of an integer, or the shortest plain decimal that reads back as the same double.
pub(crate) fn number_text(number: &ResponseNumber) -> String {
    match number {
        ResponseNumber::Unsigned(number) => number.to_string(),
        ResponseNumber::Signed(number) => number.to_string(),
        ResponseNumber::Double(number) => double_text(*number),
    }
}

/// The shortest plain decimal that reads back as `number`. Where several are as short, `Display` can
/// give one that is not the nearest with an even last digit, as other languages print; writing the
/// number again with as many decimals does. Beside a power of two that text can be another double, so
/// it is kept only when it reads back the same. `serde_json` reads it, not `str::parse`: the reader of the
/// standard library links a large table into the wasm, and that of `serde_json` is there already.
fn double_text(number: f64) -> String {
    let shortest = number.to_string();
    let Some((_, fraction)) = shortest.split_once('.') else {
        return shortest;
    };
    let nearest = format!("{number:.*}", fraction.len());
    if serde_json::from_slice(nearest.as_bytes()).ok() == Some(number) {
        nearest
    } else {
        shortest
    }
}

/// `received` on one line and with nothing invisible: a line feed, alone or after a carriage return, is a
/// space, the tab stays, and any other white space but U+0020 and any other invisible character is `\u`
/// and four digits for each UTF-16 unit.
fn escaped(received: &str) -> String {
    let mut text = String::with_capacity(received.len());
    for character in received.replace("\r\n", "\n").chars() {
        match character {
            '\n' => text.push(' '),
            '\t' => text.push('\t'),
            _ if is_plain_character(character) => text.push(character),
            _ => push_escapes(&mut text, character),
        }
    }
    text
}

/// Adds `character` to `text` as an escape for each of its UTF-16 units.
pub(super) fn push_escapes(text: &mut String, character: char) {
    for unit in character.encode_utf16(&mut [0; 2]) {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "\\u{unit:04x}");
    }
}
