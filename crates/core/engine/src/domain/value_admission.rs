// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use nolishido_pack::{QuestionType, is_hidden_character};

use super::given_value::given_inputs;
use super::{InputGuard, PlanRefusal};

/// Accepts the values `given`, by input name, that `guard` admits and that show all of their characters. Each
/// input of `question_type` is judged whole before the next one, whether a request sends it or not. A name
/// that is no input of the type is not read.
///
/// # Errors
///
/// For the first input that is refused, [`PlanRefusal::Text`] when the guard refuses its value, else
/// [`PlanRefusal::Hidden`].
pub(super) fn require_admitted_values(
    guard: &InputGuard,
    question_type: &QuestionType,
    given: &BTreeMap<String, String>,
) -> Result<(), PlanRefusal> {
    given_inputs(question_type, given)
        .try_for_each(|(input, value)| require_admitted_value(guard, input.name(), value))
}

fn require_admitted_value(guard: &InputGuard, input: &str, value: &str) -> Result<(), PlanRefusal> {
    let admitted = guard.admit(value).map_err(|refusal| PlanRefusal::Text {
        input: input.to_owned(),
        refusal,
    })?;
    if admitted.as_str().chars().any(is_not_seen) {
        return Err(PlanRefusal::Hidden {
            input: input.to_owned(),
        });
    }
    Ok(())
}

/// Whether a person does not see `character`, or sees it as a space that is another character.
fn is_not_seen(character: char) -> bool {
    is_hidden_character(character) || (character.is_whitespace() && character != ' ')
}
