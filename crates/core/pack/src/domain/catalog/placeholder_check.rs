// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use super::name_check::{is_name, names_in};
use super::{CatalogError, CatalogFault, CatalogParts};

/// Accepts a catalog where the placeholders of every template, in each language, are the names of its
/// values.
///
/// # Errors
///
/// [`CatalogFault::Placeholder`] at the text of the language that differs.
pub(crate) fn require_matching_placeholders(catalog: &CatalogParts) -> Result<(), CatalogError> {
    catalog.try_each_template(&mut |at, template| {
        let names = names_in(template.values.keys().map(String::as_str));
        let at = at.member("text");
        template.text.iter().try_for_each(|(language, text)| {
            if placeholders(text).as_ref() == Some(&names) {
                Ok(())
            } else {
                Err(CatalogError::at_pointer(
                    CatalogFault::Placeholder,
                    &at.member(language),
                ))
            }
        })
    })
}

/// The names of the placeholders of `text`, read once from the left; nothing when a brace is not part
/// of a placeholder.
pub(crate) fn placeholders(text: &str) -> Option<BTreeSet<&str>> {
    let mut pieces = text.split('{');
    if pieces.next().is_some_and(|before| before.contains('}')) {
        return None;
    }
    let mut names = BTreeSet::new();
    for piece in pieces {
        names.insert(placeholder_name(piece)?);
    }
    Some(names)
}

/// The name in `piece`, the text that follows a `{` up to the next one.
fn placeholder_name(piece: &str) -> Option<&str> {
    let (name, after) = piece.split_once('}')?;
    (is_name(name) && !after.contains('}')).then_some(name)
}
