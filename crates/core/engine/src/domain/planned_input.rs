// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_pack::{Catalog, TypeInput};

use super::given_value::GivenValue;

/// An input of a plan with the value that was given for it. Its `Debug` says its type alone.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlannedInput {
    /// The name of the input, as the question type declares it.
    pub name: String,
    /// What the input is, in the language of the plan.
    pub description: String,
    /// The value, exactly as it was given.
    pub given: String,
    /// The whole text that is sent for the value, before it is encoded; nothing when the input is not sent.
    pub sent: Option<String>,
    /// The name that stands for that text in the catalog, when it has one; a list has it only when it holds
    /// one item.
    pub known_as: Option<String>,
    /// The unit that the number is in, in the language of the plan; nothing when the catalog gives none for
    /// what is counted, and when the value counts nothing.
    pub unit: Option<String>,
}

impl PlannedInput {
    /// What a plan in `language` shows of `value`, one of its `values`, whose inputs are of `catalog`.
    pub(super) fn new(
        catalog: &Catalog,
        language: &str,
        value: &GivenValue<'_>,
        values: &[GivenValue<'_>],
    ) -> Self {
        let input = value.input;
        // The text of several items could be the one that a name stands for, and is still not that value.
        let known_as = match value.items().as_slice() {
            [only] => catalog.name_of(input, only),
            _ => None,
        };
        Self {
            name: input.name().to_owned(),
            description: description_of(input, language),
            given: value.given.to_owned(),
            sent: input.is_sent().then(|| value.text.clone()),
            known_as: known_as.map(str::to_owned),
            unit: counted_text(input, values)
                .and_then(|counted| catalog.unit(input, counted, language))
                .map(str::to_owned),
        }
    }
}

/// The text that is sent for what `input` counts, one of `values`; nothing when it counts nothing.
fn counted_text<'v>(input: &TypeInput, values: &'v [GivenValue<'_>]) -> Option<&'v str> {
    let counted = input.counts()?;
    values
        .iter()
        .find(|value| value.input.name() == counted)
        .map(|value| value.text.as_str())
}

/// The description of `input` in `language`, one that its catalog declares, so there is always one.
fn description_of(input: &TypeInput, language: &str) -> String {
    input.description(language).unwrap_or_default().to_owned()
}

impl std::fmt::Debug for PlannedInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlannedInput")
            .finish_non_exhaustive()
    }
}

/// An input of the question type of a plan that got no value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeftOutInput {
    /// The name of the input, as the question type declares it.
    pub name: String,
    /// What the input is, in the language of the plan.
    pub description: String,
    /// What is asked in place of the value, in the language of the plan; nothing when the pack does not say
    /// it. It is the word of the publisher: the engine does not know what the API takes.
    pub effect: Option<String>,
}

impl LeftOutInput {
    /// What a plan in `language` shows of `input`, which got no value.
    pub(super) fn new(input: &TypeInput, language: &str) -> Self {
        Self {
            name: input.name().to_owned(),
            description: description_of(input, language),
            effect: input.when_left_out(language).map(str::to_owned),
        }
    }
}
