// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use nolishido_pack::{Catalog, PreviewError, QuestionType, build_request};

use super::PlanRefusal;

/// The request of `question_type`, one of `catalog`, for the values `given`, by input name: its path and its
/// query, with no host.
///
/// # Errors
///
/// [`PlanRefusal::Missing`] for a value that is not given: that of a required input, or that of one that a
/// given amount counts, once every value fits. [`PlanRefusal::Request`] for any other refusal of
/// [`build_request`].
pub(super) fn request_text(
    catalog: &Catalog,
    question_type: &QuestionType,
    given: &BTreeMap<String, String>,
) -> Result<String, PlanRefusal> {
    let request =
        build_request(catalog, question_type.id(), given).map_err(|error| match error {
            PreviewError::InputMissing { input, .. } => PlanRefusal::Missing { input },
            other => PlanRefusal::Request(other),
        })?;
    require_what_is_counted(question_type, given)?;
    Ok(request)
}

/// Accepts the values `given` when each amount among them has the value that it counts.
fn require_what_is_counted(
    question_type: &QuestionType,
    given: &BTreeMap<String, String>,
) -> Result<(), PlanRefusal> {
    let missing = question_type
        .inputs()
        .filter(|input| given.contains_key(input.name()))
        .filter_map(|input| input.counts())
        .find(|counted| !given.contains_key(*counted));
    match missing {
        Some(input) => Err(PlanRefusal::Missing {
            input: input.to_owned(),
        }),
        None => Ok(()),
    }
}
