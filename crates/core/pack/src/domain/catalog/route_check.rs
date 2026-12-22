// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use super::name_check::{is_name, names_in};
use super::{
    CatalogError, CatalogFault, CatalogParts, MemberPointer, QuestionType, RequestPart, TypeInput,
};

/// The most characters of a route.
const LONGEST_ROUTE: usize = 512;

/// Accepts a catalog whose routes no URL parser rewrites, and where the placeholders of an answered
/// type's route are the wire names of its path inputs.
///
/// # Errors
///
/// [`CatalogFault::Route`] at the route.
pub(crate) fn require_routes(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let types = MemberPointer::Catalog.member("types");
    for (index, question_type) in catalog.types.iter().enumerate() {
        let at = types.entry(index);
        let routes = at.member("routes");
        for (index, route) in question_type.routes.iter().enumerate() {
            if !is_route_of(question_type, route) {
                return Err(CatalogError::at_pointer(
                    CatalogFault::Route,
                    &routes.entry(index),
                ));
            }
        }
    }
    Ok(())
}

/// Whether `route` is well formed and, unless the type is only listed, takes exactly its path inputs.
fn is_route_of(question_type: &QuestionType, route: &str) -> bool {
    route_placeholders(route).is_some_and(|placeholders| {
        question_type.listed_only || placeholders == path_names(&question_type.inputs)
    })
}

/// The wire names of the inputs sent in the path.
fn path_names(inputs: &[TypeInput]) -> BTreeSet<&str> {
    names_in(
        inputs
            .iter()
            .filter_map(|input| input.send.as_ref())
            .filter(|send| send.part == RequestPart::Path)
            .map(|send| send.name.as_str()),
    )
}

/// The names of the placeholders of `route`; nothing when it is too long, one of its segments is not
/// allowed or a placeholder is repeated.
fn route_placeholders(route: &str) -> Option<BTreeSet<&str>> {
    if route.chars().count() > LONGEST_ROUTE {
        return None;
    }
    let mut names = BTreeSet::new();
    for segment in route.strip_prefix('/')?.split('/') {
        let is_allowed = match placeholder_name(segment) {
            Some(name) => is_name(name) && names.insert(name),
            None => is_fixed_segment(segment),
        };
        if !is_allowed {
            return None;
        }
    }
    Some(names)
}

/// The text between the braces of a segment that is one placeholder.
fn placeholder_name(segment: &str) -> Option<&str> {
    segment.strip_prefix('{')?.strip_suffix('}')
}

/// Whether `segment` holds only the characters a URL never encodes and is not a dot segment.
fn is_fixed_segment(segment: &str) -> bool {
    !matches!(segment, "" | "." | "..")
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'~' | b'-'))
}
