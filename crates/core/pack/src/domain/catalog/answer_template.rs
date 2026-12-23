// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::LanguageText;

/// A block of an answer: the template of its line or lines.
#[derive(Debug)]
pub(crate) struct AnswerBlock {
    /// The path of the member the block depends on.
    pub(crate) if_present: Option<String>,
    /// The list the template is printed for each item of; nothing when it is printed once.
    pub(crate) rows: Option<BlockRows>,
    pub(crate) template: Template,
}

/// The list a block prints a row for each item of.
#[derive(Debug)]
pub(crate) struct BlockRows {
    pub(crate) path: String,
    pub(crate) from: RowsFrom,
    /// The text that stands for rows the response lacks.
    pub(crate) unavailable: Option<LanguageText>,
}

/// The end of a list that the rows of an answer come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowsFrom {
    /// The first rows, as received.
    Start,
    /// The last rows, in the order received.
    End,
}

/// A text with placeholders and the value of each, by name.
#[derive(Debug)]
pub(crate) struct Template {
    pub(crate) text: LanguageText,
    pub(crate) values: BTreeMap<String, TemplateValue>,
}

/// A value of the response, as a template prints it.
#[derive(Debug)]
pub(crate) struct TemplateValue {
    pub(crate) path: String,
    /// The path read when the first has no value.
    pub(crate) second_path: Option<String>,
    /// The id of the word that stands for `null`.
    pub(crate) null_word: Option<String>,
    pub(crate) format: ValueFormat,
    /// The name of the value for people, which no line prints.
    pub(crate) label: Option<LanguageText>,
}

/// How a value of the response is printed; a table and a unit are given by id.
#[derive(Debug)]
pub(crate) enum ValueFormat {
    Text {
        unit: Option<String>,
    },
    Flag,
    Words {
        table: Option<String>,
    },
    Name(NameTable),
    /// The items are names when there is a table, else texts.
    List(Option<NameTable>),
    /// A template of its own, whose values are not groups.
    Group(Template),
}

/// The table that names are looked up in.
#[derive(Debug)]
pub(crate) struct NameTable {
    pub(crate) id: String,
    /// The character that ends the part of a name to look up.
    pub(crate) before: Option<String>,
}
