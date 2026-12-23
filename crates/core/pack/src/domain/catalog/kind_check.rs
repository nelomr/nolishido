// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::{CatalogError, CatalogFault, InputKind, KindForm, MemberPointer};

/// Accepts `kinds` that take their own example and alias targets, and where no alias replaces a value its
/// kind takes, in its own case or in another. The patterns are compiled and the alias names are ready
/// before; the values of a choice are made ready here, and whether each kind takes numbers is worked out.
///
/// # Errors
///
/// [`CatalogFault::Kind`] at the lower bound over the higher one, the repeated choice, the example or
/// the alias; [`CatalogFault::Pattern`] at the pattern that cannot judge the alias names.
pub(crate) fn require_consistent_kinds(
    kinds: &mut BTreeMap<String, InputKind>,
) -> Result<(), CatalogError> {
    let kinds_at = MemberPointer::Catalog.member("kinds");
    for (id, kind) in kinds {
        let at = kinds_at.member(id);
        require_consistent_form(&at, &mut kind.form)?;
        require_kind(kind.judge_example(), &at.member("example"))?;
        require_right_aliases(&at, kind)?;
    }
    Ok(())
}

/// The aliases of the `kind` at `at`. Each stands for a value the kind takes; one whose name the kind takes
/// stands for that same text, and one whose name it takes in another case, for the same text but for the
/// case.
fn require_right_aliases(at: &MemberPointer<'_>, kind: &InputKind) -> Result<(), CatalogError> {
    if kind.aliases.is_empty() {
        return Ok(());
    }
    let values_in_any_case = kind
        .form
        .in_any_case()
        .ok_or_else(|| CatalogError::at_pointer(CatalogFault::Pattern, &at.member("pattern")))?;
    let aliases = at.member("aliases");
    for (name, target) in &kind.aliases {
        let keeps_its_text = name == target || !kind.accepts(name);
        let keeps_its_letters = name.eq_ignore_ascii_case(target) || !values_in_any_case.hold(name);
        require_kind(
            kind.accepts(target) && keeps_its_text && keeps_its_letters,
            &aliases.member(name),
        )?;
    }
    Ok(())
}

/// The bounds of an integer and the distinct values of a choice.
fn require_consistent_form(
    at: &MemberPointer<'_>,
    form: &mut KindForm,
) -> Result<(), CatalogError> {
    match form {
        KindForm::Integer { min, max } => require_kind(min <= max, &at.member("min")),
        KindForm::Choice(values) => values.make_ready().map_or(Ok(()), |index| {
            require_kind(false, &at.member("values").entry(index))
        }),
        KindForm::Pattern(_) | KindForm::Decimal => Ok(()),
    }
}

fn require_kind(holds: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if holds {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Kind, at))
    }
}
