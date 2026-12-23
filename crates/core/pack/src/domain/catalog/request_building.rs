// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::input_check::{SentParameter, require_declared_names, sent_parameters};
use super::percent_encoding::percent_encoded;
use super::route_check::placeholder_name;
use super::{Catalog, PreviewError, RequestPart, answered_type};

/// The one request of a question type for the values of `inputs`, by input name, as given: its route,
/// then `?` and the query when there is one, with no host. It is sent as a `GET` with no body.
///
/// It only checks that the values fit the catalog: no guard has searched them for a secret, no check has
/// said that they are genuine and no person has seen what would be sent. To send a request, make a plan with
/// `Engine::plan` of the crate `nolishido-engine`, and send the request that the plan gives.
///
/// # Errors
///
/// [`PreviewError`] with the first fault, in this order: `Preview.UnknownType` when the catalog has no
/// type `type_id`; `Preview.ListedOnly` when that type answers nothing; `Input.Unknown` when a name
/// given is not one of its inputs; and, input by input in the order of the type, `Input.Missing` when a
/// required one is not given and `Input.Value` when a value does not fit.
pub fn build_request(
    catalog: &Catalog,
    type_id: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<String, PreviewError> {
    let question_type = answered_type(catalog, type_id)?;
    require_declared_names(question_type, inputs)?;
    let parameters = sent_parameters(&catalog.parts().kinds, question_type, inputs)?;
    // A checked catalog gives an answered type one route and a required input for each placeholder of
    // it, so there is always a path; without one there would be nothing to ask.
    let path = question_type
        .routes
        .first()
        .and_then(|route| path_text(route, &parameters))
        .ok_or(PreviewError::ListedOnly)?;
    let query = query_text(&parameters);
    Ok(if query.is_empty() {
        path
    } else {
        format!("{path}?{query}")
    })
}

/// `route` with the value of a path parameter in the place of each placeholder; nothing when one has no
/// value.
fn path_text(route: &str, parameters: &[SentParameter<'_>]) -> Option<String> {
    let mut segments = Vec::new();
    for segment in route.split('/') {
        segments.push(match placeholder_name(segment) {
            Some(name) => parameters
                .iter()
                .find(|parameter| parameter.part == RequestPart::Path && parameter.name == name)
                .map(|parameter| percent_encoded(&parameter.text))?,
            None => segment.to_owned(),
        });
    }
    Some(segments.join("/"))
}

/// The parameters of the query, joined by `&` in their order; empty when there are none.
fn query_text(parameters: &[SentParameter<'_>]) -> String {
    parameters
        .iter()
        .filter(|parameter| parameter.part == RequestPart::Query)
        .map(|parameter| format!("{}={}", parameter.name, percent_encoded(&parameter.text)))
        .collect::<Vec<_>>()
        .join("&")
}
