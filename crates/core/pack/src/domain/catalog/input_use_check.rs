// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};

use super::name_check::names_in;
use super::{
    CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, MemberPointer, QuestionType,
    RequestPart, TypeInput, WireParameter,
};

/// Accepts a catalog where every input is sent or compared by a refusal rule, each use is one its kind and
/// its number of values have a meaning for, and an order names only inputs that it fills, in their order.
///
/// # Errors
///
/// [`CatalogFault::Input`] at the input, or at the member that names it when a rule cannot compare it or the
/// order cannot take it.
pub(crate) fn require_input_uses(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let types = MemberPointer::Catalog.member("types");
    for (index, question_type) in catalog.types.iter().enumerate() {
        let at = types.entry(index);
        require_used_inputs(&at, question_type, &catalog.kinds)?;
        require_comparable_inputs(&at, question_type, &catalog.kinds)?;
        require_right_order(&at.member("by_order"), question_type)?;
    }
    Ok(())
}

fn require_used_inputs(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
    kinds: &BTreeMap<String, InputKind>,
) -> Result<(), CatalogError> {
    let compared = names_in(
        question_type
            .refusals
            .iter()
            .map(|rule| rule.input.as_str()),
    );
    let inputs = at.member("inputs");
    for (index, input) in question_type.inputs.iter().enumerate() {
        let is_used = match &input.send {
            Some(send) => is_sendable(input, send, kinds),
            None => compared.contains(input.name.as_str()),
        };
        require_input(is_used, &inputs.entry(index))?;
    }
    Ok(())
}

/// Whether `input` can be sent as `send`: in the path, whole and always given; in the query, as two
/// parameters only when it is one value of a pattern.
fn is_sendable(
    input: &TypeInput,
    send: &WireParameter,
    kinds: &BTreeMap<String, InputKind>,
) -> bool {
    let is_split = send.split.is_some();
    match send.part {
        RequestPart::Path => input.required && input.max_items.is_none() && !is_split,
        RequestPart::Query => {
            !is_split
                || is_one_value_of(input, kinds, |kind| {
                    matches!(kind.form, KindForm::Pattern(_))
                })
        }
    }
}

/// The inputs the refusal rules compare: each one number.
fn require_comparable_inputs(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
    kinds: &BTreeMap<String, InputKind>,
) -> Result<(), CatalogError> {
    let numbers = names_in(
        question_type
            .inputs
            .iter()
            .filter(|input| {
                is_one_value_of(input, kinds, |kind| {
                    matches!(kind.form, KindForm::Decimal | KindForm::Integer { .. })
                })
            })
            .map(|input| input.name.as_str()),
    );
    let refusals = at.member("refusals");
    for (index, rule) in question_type.refusals.iter().enumerate() {
        require_input(
            numbers.contains(rule.input.as_str()),
            &refusals.entry(index).member("over").member("input"),
        )?;
    }
    Ok(())
}

/// The `by_order` of a question type, at `at`. Each name is looked for after the input of the one before it.
fn require_right_order(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
) -> Result<(), CatalogError> {
    let mut inputs_after = question_type.inputs.iter();
    question_type
        .by_order
        .iter()
        .enumerate()
        .try_for_each(|(index, name)| {
            let is_right =
                inputs_after.any(|input| input.name == *name && is_filled_by_order(input));
            require_input(is_right, &at.entry(index))
        })
}

/// Whether the order alone can give `input` a value: it needs no mark, is no amount of another input, and
/// takes no list, whose end nothing would tell from the next value.
fn is_filled_by_order(input: &TypeInput) -> bool {
    !input.only_marked && input.counts.is_none() && input.max_items.is_none()
}

/// Accepts a catalog where each input that counts another takes one number, and the other stands before it,
/// takes one value that is no number, is counted once and is required when the first is. Every kind says
/// already whether it takes numbers.
///
/// # Errors
///
/// [`CatalogFault::Input`] at the `counts` of the input.
pub(crate) fn require_counted_inputs(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let types = MemberPointer::Catalog.member("types");
    catalog
        .types
        .iter()
        .enumerate()
        .try_for_each(|(index, question_type)| {
            let at = types.entry(index);
            require_right_counts(&at.member("inputs"), &question_type.inputs, &catalog.kinds)
        })
}

/// The inputs of a question type that count another.
fn require_right_counts(
    at: &MemberPointer<'_>,
    inputs: &[TypeInput],
    kinds: &BTreeMap<String, InputKind>,
) -> Result<(), CatalogError> {
    let required = names_in(
        inputs
            .iter()
            .filter(|input| input.required)
            .map(|input| input.name.as_str()),
    );
    let mut countable = BTreeSet::new();
    for (index, input) in inputs.iter().enumerate() {
        require_input(
            is_right_count(input, kinds, &required, &mut countable),
            &at.entry(index).member("counts"),
        )?;
        if is_one_value_of(input, kinds, |kind| !kind.takes_numbers) {
            countable.insert(input.name.as_str());
        }
    }
    Ok(())
}

/// Whether `input` counts nothing, or is one number that counts an input of `countable`: those before it
/// that can be counted and are not yet. A required one counts only one of `required`. It takes the counted
/// one out.
fn is_right_count(
    input: &TypeInput,
    kinds: &BTreeMap<String, InputKind>,
    required: &BTreeSet<&str>,
    countable: &mut BTreeSet<&str>,
) -> bool {
    input.counts().is_none_or(|counted| {
        is_one_value_of(input, kinds, |kind| kind.takes_numbers)
            && (!input.required || required.contains(counted))
            && countable.remove(counted)
    })
}

/// Whether `input` takes one value, of a kind that is as `is_expected` says.
fn is_one_value_of(
    input: &TypeInput,
    kinds: &BTreeMap<String, InputKind>,
    is_expected: impl Fn(&InputKind) -> bool,
) -> bool {
    input.max_items.is_none() && kinds.get(&input.kind).is_some_and(is_expected)
}

fn require_input(holds: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if holds {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Input, at))
    }
}
