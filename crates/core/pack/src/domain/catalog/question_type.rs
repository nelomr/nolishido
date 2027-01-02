// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::language_check::texts_by_language;
use super::{AmountUnit, AnswerBlock, LanguageText, LanguageTexts, RefusalRule};

/// A question type: what a question gives, the routes that answer it and the template of its answer.
#[derive(Debug)]
pub struct QuestionType {
    pub(crate) id: String,
    pub(crate) topic: String,
    pub(crate) scope: Option<String>,
    pub(crate) profiles: Vec<String>,
    pub(crate) title: LanguageText,
    pub(crate) examples: LanguageTexts,
    pub(crate) keywords: LanguageTexts,
    pub(crate) inputs: Vec<TypeInput>,
    /// The names of the inputs whose values the order tells apart; none when the catalog lists none.
    pub(crate) by_order: Vec<String>,
    pub(crate) routes: Vec<String>,
    /// Whether the type only shows its routes, and answers nothing.
    pub(crate) listed_only: bool,
    /// The blocks of the answer; nothing when the type gives none, not even an empty list.
    pub(crate) answer: Option<Vec<AnswerBlock>>,
    pub(crate) refusals: Vec<RefusalRule>,
}

impl QuestionType {
    /// The id of the type, unique among the types of its catalog.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The id of the scope of the type; nothing when the catalog gives it none.
    #[must_use]
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    /// The title of the type in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn title(&self, language: &str) -> Option<&str> {
        self.title.get(language).map(String::as_str)
    }

    /// The example questions of the type in `language`, one that the catalog declares, spelled as it
    /// spells it; nothing in another one.
    #[must_use]
    pub fn examples(&self, language: &str) -> Option<&[String]> {
        self.examples.get(language).map(Vec::as_slice)
    }

    /// The id of the topic of the type.
    #[must_use]
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// The ids of the profiles of the type, as the catalog lists them.
    #[must_use]
    pub fn profiles(&self) -> &[String] {
        &self.profiles
    }

    /// The routes of the type, as the catalog writes them.
    #[must_use]
    pub fn routes(&self) -> &[String] {
        &self.routes
    }

    /// The words that name the type in a question: each language, by its tag, with its words.
    pub fn keywords(&self) -> impl Iterator<Item = (&str, &[String])> {
        texts_by_language(&self.keywords)
    }

    /// The inputs of the type, in the order of the catalog.
    pub fn inputs(&self) -> impl Iterator<Item = &TypeInput> {
        self.inputs.iter()
    }

    /// Whether the type only shows its routes: it takes no input and has no request and no answer.
    #[must_use]
    pub fn is_listed_only(&self) -> bool {
        self.listed_only
    }

    /// The names of the inputs whose values the order in which they are given tells apart, in the order of
    /// the inputs. In every language, each value is of the first of them that can take it and has none yet.
    /// None when the catalog says nothing of the order.
    #[must_use]
    pub fn by_order(&self) -> &[String] {
        &self.by_order
    }
}

/// An input of a question type.
#[derive(Debug)]
pub struct TypeInput {
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) required: bool,
    pub(crate) description: LanguageText,
    pub(crate) send: Option<WireParameter>,
    /// The most values of an input that is a list; nothing when it takes one value.
    pub(crate) max_items: Option<u64>,
    /// The words that, right before a value of a question, point it at this input.
    pub(crate) marks: Option<LanguageTexts>,
    /// Whether a question gives this input a value only right after one of its marks.
    pub(crate) only_marked: bool,
    /// The words that, next to a number, say that it is no value of this input.
    pub(crate) not_beside: Option<LanguageTexts>,
    /// What is asked, for people, when the input gets no value.
    pub(crate) when_left_out: Option<LanguageText>,
    /// The name of the input whose value this one is an amount of.
    pub(crate) counts: Option<String>,
    /// More about its value, for who asks to read it, in place of the help of its kind.
    pub(crate) help: Option<LanguageText>,
    /// The units its number can be in, by what is counted; none when the catalog names none.
    pub(crate) units: Vec<AmountUnit>,
}

impl TypeInput {
    /// The name of the input, unique in its type.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What the input is, for people, in `language`, one that the catalog declares, spelled as it spells
    /// it; nothing in another one.
    #[must_use]
    pub fn description(&self, language: &str) -> Option<&str> {
        self.description.get(language).map(String::as_str)
    }

    /// Whether a request sends the value of the input.
    #[must_use]
    pub fn is_sent(&self) -> bool {
        self.send.is_some()
    }

    /// The id of the kind of its values.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The most items of the list the input takes; nothing when it takes one value and no list.
    #[must_use]
    pub fn max_items(&self) -> Option<u64> {
        self.max_items
    }

    /// Whether a request needs a value for the input.
    #[must_use]
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// The words that, right before a value of a question, point it at this input: each language, by its
    /// tag, with its words, which may be none. No language when the input has no such aid.
    pub fn marks(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.marks.iter().flat_map(texts_by_language)
    }

    /// Whether a question gives this input a value only right after one of its marks.
    #[must_use]
    pub fn is_only_marked(&self) -> bool {
        self.only_marked
    }

    /// The words that, next to a number, say that it is no value of this input: each language, by its tag,
    /// with its words, which may be none. No language when the input has no such aid.
    pub fn not_beside(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.not_beside.iter().flat_map(texts_by_language)
    }

    /// What is asked, for people, when the input gets no value, in `language`, one that the catalog declares,
    /// spelled as it spells it; nothing when the catalog does not say it.
    #[must_use]
    pub fn when_left_out(&self, language: &str) -> Option<&str> {
        self.when_left_out
            .as_ref()
            .and_then(|text| text.get(language))
            .map(String::as_str)
    }

    /// The name of the input of the same type whose value this input is an amount of, one that is required
    /// when this one is; nothing when it counts none.
    #[must_use]
    pub fn counts(&self) -> Option<&str> {
        self.counts.as_deref()
    }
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
