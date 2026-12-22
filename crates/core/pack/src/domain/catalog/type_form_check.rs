// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{CatalogError, CatalogFault, CatalogParts, MemberPointer, QuestionType};

/// Accepts a catalog whose question types are each answered from one route or only listed.
///
/// # Errors
///
/// [`CatalogFault::Answer`] at the question type that is neither.
pub(crate) fn require_type_forms(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let types = MemberPointer::Catalog.member("types");
    catalog
        .types
        .iter()
        .enumerate()
        .try_for_each(|(index, question_type)| {
            if is_answered(question_type) || is_only_listed(question_type) {
                Ok(())
            } else {
                Err(CatalogError::at_pointer(
                    CatalogFault::Answer,
                    &types.entry(index),
                ))
            }
        })
}

/// Whether the type has one route and an answer that is not empty.
fn is_answered(question_type: &QuestionType) -> bool {
    !question_type.listed_only
        && question_type.routes.len() == 1
        && question_type
            .answer
            .as_ref()
            .is_some_and(|blocks| !blocks.is_empty())
}

/// Whether the type has routes to display and nothing to ask or answer with.
fn is_only_listed(question_type: &QuestionType) -> bool {
    question_type.listed_only
        && !question_type.routes.is_empty()
        && question_type.inputs.is_empty()
        && question_type.answer.is_none()
        && question_type.refusals.is_empty()
}
