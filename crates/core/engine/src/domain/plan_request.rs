// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

/// What an [`Engine`](crate::Engine) is asked to plan: a question type, the language to show the plan in and
/// the value given for each input.
///
/// Its `Debug` says its type alone.
pub struct PlanRequest<'a> {
    pub(super) type_id: &'a str,
    pub(super) language: &'a str,
    pub(super) inputs: &'a BTreeMap<String, String>,
}

impl<'a> PlanRequest<'a> {
    /// The request to plan the question type `type_id`, shown in `language`, with the values of `inputs`, by
    /// input name.
    #[must_use]
    pub fn new(type_id: &'a str, language: &'a str, inputs: &'a BTreeMap<String, String>) -> Self {
        Self {
            type_id,
            language,
            inputs,
        }
    }
}

impl std::fmt::Debug for PlanRequest<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlanRequest")
            .finish_non_exhaustive()
    }
}
