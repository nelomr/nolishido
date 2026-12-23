// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use nolishido_pack::{Catalog, QuestionType, TypeInput};

use super::PlanRefusal;

/// A value given for an input of a question type, with the text that it stands for.
pub(super) struct GivenValue<'a> {
    pub(super) input: &'a TypeInput,
    /// The value, exactly as it was given.
    pub(super) given: &'a str,
    /// The text that a request sends for it, or would send if the input were sent.
    pub(super) text: String,
}

impl GivenValue<'_> {
    /// The texts of its items, when the input takes a list; else its one text.
    pub(super) fn items(&self) -> Vec<&str> {
        if self.input.max_items().is_some() {
            self.text.split(',').collect()
        } else {
            vec![&self.text]
        }
    }
}

/// The inputs of `question_type` that have a value in `given`, by input name, each with it, in the order of the
/// type.
pub(super) fn given_inputs<'a>(
    question_type: &'a QuestionType,
    given: &'a BTreeMap<String, String>,
) -> impl Iterator<Item = (&'a TypeInput, &'a str)> {
    question_type
        .inputs()
        .filter_map(|input| Some((input, given.get(input.name())?.as_str())))
}

/// The values `given`, by input name, for the inputs of `question_type`, one of `catalog`, in its order.
///
/// # Errors
///
/// [`PlanRefusal::NotGenuine`] for a value that stands for no text. One that has a request always does; without
/// a text no check could judge it.
pub(super) fn given_values<'a>(
    catalog: &Catalog,
    question_type: &'a QuestionType,
    given: &'a BTreeMap<String, String>,
) -> Result<Vec<GivenValue<'a>>, PlanRefusal> {
    given_inputs(question_type, given)
        .map(|(input, value)| {
            let text = catalog
                .value_text(input, value)
                .ok_or_else(|| PlanRefusal::not_genuine(input))?;
            Ok(GivenValue {
                input,
                given: value,
                text,
            })
        })
        .collect()
}
