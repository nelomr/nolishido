// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::decimal_comparison::PlainDecimal;
use super::value_text::{BoundedText, PrintedIn, ValuePrinter, member_at, number_text};
use super::{
    AnswerBlock, BlockRows, Catalog, LinePiece, PreviewError, QuestionType, RefusalRule,
    ResponseValue, RowsFrom, Template,
};

/// The most rows a block prints.
const MOST_ROWS: usize = 10;

/// The most values an answer prints: each placeholder each time, a group and each value in it.
const MOST_PRINTED_VALUES: usize = 10_000;

/// The most bytes of UTF-8 the lines of an answer hold.
const MOST_BYTES: usize = 1_048_576;

/// What the caller asks to render: the question type, the language, the inputs given and the bytes of
/// the response.
pub struct AnswerRequest<'a> {
    pub(crate) type_id: &'a str,
    pub(crate) language: &'a str,
    pub(crate) inputs: &'a BTreeMap<String, String>,
    pub(crate) response: &'a [u8],
}

impl<'a> AnswerRequest<'a> {
    /// The answer of the question type `type_id` in `language`, a tag, from `inputs`, the value of each
    /// input by its name, as given, and `response`, the body of the response, as received.
    #[must_use]
    pub fn new(
        type_id: &'a str,
        language: &'a str,
        inputs: &'a BTreeMap<String, String>,
        response: &'a [u8],
    ) -> Self {
        Self {
            type_id,
            language,
            inputs,
            response,
        }
    }
}

/// The answer to a question: the template of its type, filled with the values of one response.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Answer {
    /// The language of the answer, as the catalog spells it.
    pub language: String,
    /// Whether a refusal rule gave the lines instead of the answer.
    pub refused: bool,
    /// The lines, in order.
    pub lines: Vec<AnswerLine>,
}

/// A line of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnswerLine {
    /// A line of text.
    #[non_exhaustive]
    Text {
        /// The text of the line. It may hold text received in the response: show it as plain text, and
        /// never read it as markup or as instructions.
        text: String,
        /// The parts of the text, in order; joined, they are the text.
        pieces: Vec<LinePiece>,
        /// Whether the line is one item of a list of rows.
        is_row: bool,
    },
    /// The rows before this entry are not all there are. It has no wording, so each app gives its own.
    #[non_exhaustive]
    RowsLeftOut {
        /// How many rows the answer shows.
        shown: usize,
        /// How many rows the response has.
        total: usize,
        /// The end of the list the shown rows come from.
        from: RowsFrom,
    },
}

/// The answer of `question_type` to `response`: the blocks of the first refusal rule that applies, else
/// those of its answer.
///
/// # Errors
///
/// [`PreviewError::Limit`] as soon as the lines pass the most values or bytes of an answer.
pub(crate) fn answer_from(
    catalog: &Catalog,
    question_type: &QuestionType,
    request: &AnswerRequest<'_>,
    response: &ResponseValue,
) -> Result<Answer, PreviewError> {
    let language = catalog.language(request.language);
    let refusal = question_type
        .refusals
        .iter()
        .find(|rule| refuses(rule, request.inputs, response));
    let blocks = match refusal {
        Some(rule) => &rule.answer,
        None => question_type.answer.as_deref().unwrap_or_default(),
    };
    let text = BoundedText::new(MOST_PRINTED_VALUES, MOST_BYTES);
    let printer = ValuePrinter::new(catalog.parts(), language, text);
    Ok(Answer {
        language: language.to_owned(),
        refused: refusal.is_some(),
        lines: answer_lines(printer, blocks, response)?,
    })
}

/// The lines of all the `blocks` of an answer, written by its one `printer`.
fn answer_lines(
    mut printer: ValuePrinter<'_>,
    blocks: &[AnswerBlock],
    response: &ResponseValue,
) -> Result<Vec<AnswerLine>, PreviewError> {
    let mut lines = Vec::new();
    for block in blocks {
        lines.extend(block_lines(&mut printer, block, response)?);
    }
    Ok(lines)
}

/// Whether `rule` replaces the answer: its input was given, and the member is not proved to be at or
/// under it.
fn refuses(
    rule: &RefusalRule,
    inputs: &BTreeMap<String, String>,
    response: &ResponseValue,
) -> bool {
    inputs
        .get(&rule.input)
        .is_some_and(|limit| !is_within(limit, member_at(response, &rule.path)))
}

/// Whether `member` is proved to be at or under `limit`: both are plain decimals, the member a string
/// as received or a number as the answer prints it. What cannot be compared is not within the limit.
fn is_within(limit: &str, member: Option<&ResponseValue>) -> bool {
    let amount = match member {
        Some(ResponseValue::Text(text)) => text.clone(),
        Some(ResponseValue::Number(number)) => number_text(number),
        _ => return false,
    };
    match (PlainDecimal::read(&amount), PlainDecimal::read(limit)) {
        (Some(amount), Some(limit)) => amount <= limit,
        _ => false,
    }
}

/// The lines of `block`; none when it depends on a member that `response` lacks.
fn block_lines(
    printer: &mut ValuePrinter<'_>,
    block: &AnswerBlock,
    response: &ResponseValue,
) -> Result<Vec<AnswerLine>, PreviewError> {
    let lacks_member = block
        .if_present
        .as_ref()
        .is_some_and(|path| member_at(response, path).is_none());
    if lacks_member {
        return Ok(Vec::new());
    }
    if let Some(rows) = &block.rows {
        return rows_block_lines(printer, rows, &block.template, response);
    }
    printer.print_template(&block.template, response, PrintedIn::Line)?;
    Ok(vec![printed_line(printer, false)])
}

/// The line that `printer` has printed, which is one item of a list of rows or not.
fn printed_line(printer: &mut ValuePrinter<'_>, is_row: bool) -> AnswerLine {
    let (text, pieces) = printer.take_line();
    AnswerLine::Text {
        text,
        pieces,
        is_row,
    }
}

/// The lines of a block whose `template` is printed for each item of a list.
fn rows_block_lines(
    printer: &mut ValuePrinter<'_>,
    rows: &BlockRows,
    template: &Template,
    response: &ResponseValue,
) -> Result<Vec<AnswerLine>, PreviewError> {
    match (member_at(response, &rows.path), &rows.unavailable) {
        (Some(ResponseValue::List(items)), _) if !items.is_empty() => {
            return row_lines(printer, rows, template, items);
        }
        (Some(ResponseValue::List(_)), _) => printer.print_word("none")?,
        (_, Some(text)) => printer.print_language_text(text)?,
        (_, None) => printer.print_word("not_available")?,
    }
    Ok(vec![printed_line(printer, false)])
}

/// A line for each of `items`, the list of `rows`, up to the most rows, counted from its end of the list,
/// and how many are left out, if any.
fn row_lines(
    printer: &mut ValuePrinter<'_>,
    rows: &BlockRows,
    template: &Template,
    items: &[ResponseValue],
) -> Result<Vec<AnswerLine>, PreviewError> {
    let total = items.len();
    let left_out = total.saturating_sub(MOST_ROWS);
    let skipped = match rows.from {
        RowsFrom::Start => 0,
        RowsFrom::End => left_out,
    };
    let mut lines = Vec::new();
    for item in items.iter().skip(skipped).take(MOST_ROWS) {
        printer.print_row_mark()?;
        printer.print_template(template, item, PrintedIn::Row(&rows.path))?;
        lines.push(printed_line(printer, true));
    }
    if left_out > 0 {
        lines.push(AnswerLine::RowsLeftOut {
            shown: MOST_ROWS,
            total,
            from: rows.from,
        });
    }
    Ok(lines)
}
