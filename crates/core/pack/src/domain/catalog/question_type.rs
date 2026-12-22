// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{AnswerBlock, LanguageText, LanguageTexts, RefusalRule};

/// A question type: what a question gives, the routes that answer it and the template of its answer.
#[derive(Debug)]
pub(crate) struct QuestionType {
    pub(crate) id: String,
    pub(crate) topic: String,
    pub(crate) scope: Option<String>,
    pub(crate) profiles: Vec<String>,
    pub(crate) title: LanguageText,
    pub(crate) examples: LanguageTexts,
    pub(crate) keywords: LanguageTexts,
    pub(crate) inputs: Vec<TypeInput>,
    pub(crate) routes: Vec<String>,
    /// Whether the type only shows its routes, and answers nothing.
    pub(crate) listed_only: bool,
    /// The blocks of the answer; nothing when the type gives none, not even an empty list.
    pub(crate) answer: Option<Vec<AnswerBlock>>,
    pub(crate) refusals: Vec<RefusalRule>,
}

/// An input of a question type.
#[derive(Debug)]
pub(crate) struct TypeInput {
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) required: bool,
    pub(crate) description: LanguageText,
    pub(crate) send: Option<WireParameter>,
    /// The most values of an input that is a list; nothing when it takes one value.
    pub(crate) max_items: Option<u64>,
    /// The words that, right before a value of a question, point it at this input.
    pub(crate) marks: Option<LanguageTexts>,
    /// The words that, next to a number, say that it is no value of this input.
    pub(crate) not_beside: Option<LanguageTexts>,
}

/// Where the value of an input goes in the request.
#[derive(Debug)]
pub(crate) struct WireParameter {
    pub(crate) part: RequestPart,
    pub(crate) name: String,
    /// How the value is cut, when it is sent as two parameters.
    pub(crate) split: Option<ValueSplit>,
}

/// How one value is sent as two parameters.
#[derive(Debug)]
pub(crate) struct ValueSplit {
    /// The character the value is cut at, where it is first.
    pub(crate) at: String,
    /// The name of the parameter that sends the part after it.
    pub(crate) rest: String,
}

/// The part of a request that holds a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RequestPart {
    Path,
    Query,
}
