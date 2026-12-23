// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};

use super::name_check::names_in;
use super::{
    InputKind, KindForm, PreviewError, QuestionType, RequestPart, TypeInput, WireParameter,
};

/// A parameter of a request: its value passed every rule and is not encoded yet.
pub(crate) struct SentParameter<'a> {
    pub(crate) part: RequestPart,
    /// The wire name.
    pub(crate) name: &'a str,
    pub(crate) text: String,
}

/// Accepts `inputs` whose names are all inputs of `question_type`, in the same case.
///
/// # Errors
///
/// [`PreviewError::InputUnknown`] when one is not.
pub(crate) fn require_declared_names(
    question_type: &QuestionType,
    inputs: &BTreeMap<String, String>,
) -> Result<(), PreviewError> {
    let declared = names_in(question_type.inputs.iter().map(|input| input.name.as_str()));
    if inputs.keys().all(|name| declared.contains(name.as_str())) {
        Ok(())
    } else {
        Err(PreviewError::InputUnknown)
    }
}

/// Accepts `inputs` that hold every required input of `question_type`, sent or not. No value is judged.
///
/// # Errors
///
/// [`PreviewError::InputMissing`] for the first one, in the order of the type, that is not given.
pub(crate) fn require_given_inputs(
    question_type: &QuestionType,
    inputs: &BTreeMap<String, String>,
) -> Result<(), PreviewError> {
    question_type
        .inputs
        .iter()
        .try_for_each(|input| given_value(input, inputs).map(|_| ()))
}

/// The value of `input` in `inputs`; nothing when it is optional and not given.
///
/// # Errors
///
/// [`PreviewError::InputMissing`] when it is required and not given.
fn given_value<'v>(
    input: &TypeInput,
    inputs: &'v BTreeMap<String, String>,
) -> Result<Option<&'v str>, PreviewError> {
    match inputs.get(&input.name) {
        None if input.required => Err(PreviewError::InputMissing {
            input: input.name.clone(),
        }),
        value => Ok(value.map(String::as_str)),
    }
}

/// The parameters that `inputs`, the values given by input name, put in the request of `question_type`,
/// in the order of the type. An input that is not sent is judged too.
///
/// # Errors
///
/// The first fault in the order of the type: [`PreviewError::InputMissing`] for a required input that is
/// not given, and [`PreviewError::InputValue`] for a value that does not fit.
pub(crate) fn sent_parameters<'a>(
    kinds: &BTreeMap<String, InputKind>,
    question_type: &'a QuestionType,
    inputs: &BTreeMap<String, String>,
) -> Result<Vec<SentParameter<'a>>, PreviewError> {
    let mut parameters = Vec::new();
    for input in &question_type.inputs {
        if let Some(value) = given_value(input, inputs)? {
            let sent = input_text(kinds, input, value)
                .and_then(|text| parameters_of(input, text))
                .ok_or_else(|| PreviewError::InputValue {
                    input: input.name.clone(),
                })?;
            parameters.extend(sent);
        }
    }
    Ok(parameters)
}

/// The parameters of `text`, the text of `input`: none when the input is not sent; nothing when it cannot be
/// sent.
fn parameters_of(input: &TypeInput, text: String) -> Option<Vec<SentParameter<'_>>> {
    match &input.send {
        Some(send) => wire_parameters(send, text),
        None => Some(Vec::new()),
    }
}

/// The text of `value`, given for `input`, whose kind is one of `kinds`: that of one value, or of a list
/// when the input takes one. Nothing when the value does not fit.
pub(crate) fn input_text(
    kinds: &BTreeMap<String, InputKind>,
    input: &TypeInput,
    value: &str,
) -> Option<String> {
    let kind = kinds.get(&input.kind)?;
    match input.max_items {
        Some(max_items) => list_text(kind, value, max_items),
        None => value_text(kind, value).map(str::to_owned),
    }
}

/// The text to send for one `value`: the one it stands for in its kind, an integer without leading zeros.
fn value_text<'v>(kind: &'v InputKind, value: &'v str) -> Option<&'v str> {
    let text = kind.value_of(value)?;
    Some(match kind.form {
        KindForm::Integer { .. } => without_leading_zeros(text),
        _ => text,
    })
}

/// The integer `digits` in its shortest form, `0` for zero.
fn without_leading_zeros(digits: &str) -> &str {
    match digits.trim_start_matches('0') {
        "" => "0",
        shortest => shortest,
    }
}

/// The text to send for a list: that of each item of `value`, joined by a comma. Nothing when there are
/// more than `max_items`, which are not read, or when an item does not fit, repeats another or would be
/// read as two.
fn list_text(kind: &InputKind, value: &str, max_items: u64) -> Option<String> {
    let mut items_left = max_items;
    let mut seen = BTreeSet::new();
    let mut texts = Vec::new();
    for item in value.split(',') {
        items_left = items_left.checked_sub(1)?;
        let text = value_text(kind, item.trim_matches(' '))?;
        if text.contains(',') || !seen.insert(text) {
            return None;
        }
        texts.push(text);
    }
    Some(texts.join(","))
}

/// The parameters that send `text` as `send` says: two when it is cut, else one. Nothing when a part of
/// it is empty, or when it would be a dot segment of the path.
fn wire_parameters(send: &WireParameter, text: String) -> Option<Vec<SentParameter<'_>>> {
    let parameter = |name, text| SentParameter {
        part: send.part,
        name,
        text,
    };
    let parts = send
        .split
        .as_ref()
        .and_then(|split| Some((text.split_once(&split.at)?, &split.rest)));
    match parts {
        Some((("", _) | (_, ""), _)) => None,
        Some(((first, rest), rest_name)) => Some(vec![
            parameter(&send.name, first.to_owned()),
            parameter(rest_name, rest.to_owned()),
        ]),
        None if send.part == RequestPart::Path && matches!(text.as_str(), "." | "..") => None,
        None => Some(vec![parameter(&send.name, text)]),
    }
}
