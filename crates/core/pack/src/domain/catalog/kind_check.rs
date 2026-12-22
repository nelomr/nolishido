// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use super::{CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, MemberPointer};

/// Accepts a catalog whose kinds take their own example and alias targets, and where no alias replaces
/// a value its kind takes. The patterns are compiled before.
///
/// # Errors
///
/// [`CatalogFault::Kind`] at the lower bound over the higher one, the repeated choice, the example or
/// the alias.
pub(crate) fn require_consistent_kinds(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let kinds = MemberPointer::Catalog.member("kinds");
    for (id, kind) in &catalog.kinds {
        let at = kinds.member(id);
        require_consistent_form(&at, &kind.form)?;
        require_kind(
            kind.example
                .as_ref()
                .is_none_or(|example| is_fitting_example(kind, example)),
            &at.member("example"),
        )?;
        let aliases = at.member("aliases");
        let values = kind.accepted_values();
        for (name, target) in &kind.aliases {
            require_kind(
                values.contains(target) && (name == target || !values.contains(name)),
                &aliases.member(name),
            )?;
        }
    }
    Ok(())
}

/// The bounds of an integer and the distinct values of a choice.
fn require_consistent_form(at: &MemberPointer<'_>, form: &KindForm) -> Result<(), CatalogError> {
    match form {
        KindForm::Integer { min, max } => require_kind(min <= max, &at.member("min")),
        KindForm::Choice(values) => {
            let at = at.member("values");
            let mut seen = BTreeSet::new();
            values.iter().enumerate().try_for_each(|(index, value)| {
                require_kind(seen.insert(value.as_str()), &at.entry(index))
            })
        }
        KindForm::Pattern(_) | KindForm::Decimal => Ok(()),
    }
}

/// Whether `example` is a value of `kind` or one of its alias names, ignoring ASCII case.
fn is_fitting_example(kind: &InputKind, example: &str) -> bool {
    kind.accepts(example)
        || kind
            .aliases
            .keys()
            .any(|name| name.eq_ignore_ascii_case(example))
}

fn require_kind(holds: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if holds {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Kind, at))
    }
}
