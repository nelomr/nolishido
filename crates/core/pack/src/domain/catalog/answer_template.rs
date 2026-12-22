// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::LanguageText;

/// A block of an answer: the template of its line or lines.
#[derive(Debug)]
pub(crate) struct AnswerBlock {
    pub(crate) template: Template,
    /// The text that stands for rows the response lacks.
    pub(crate) unavailable: Option<LanguageText>,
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
    /// The id of the word that stands for `null`.
    pub(crate) null_word: Option<String>,
    pub(crate) format: ValueFormat,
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
    Name {
        table: String,
    },
    List {
        table: Option<String>,
    },
    /// A template of its own, whose values are not groups.
    Group(Template),
}
