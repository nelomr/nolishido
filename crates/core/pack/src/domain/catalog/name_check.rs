// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use super::{
    CatalogError, CatalogFault, CatalogParts, InputKind, MemberPointer, QuestionType, RequestPart,
    TypeInput, WireParameter,
};

/// The most characters of an id or a name.
const LONGEST_NAME: usize = 64;

/// Accepts a catalog whose ids and names are well formed and unique where they are declared. It leaves the
/// alias names ready to be looked up.
///
/// # Errors
///
/// [`CatalogFault::Id`] at the malformed or later member, or at the map that holds it when it is a key.
pub(crate) fn require_names(catalog: &mut CatalogParts) -> Result<(), CatalogError> {
    let root = MemberPointer::Catalog;
    require_ids(catalog.words.keys(), &root.member("words"))?;
    require_ids(catalog.tables.keys(), &root.member("tables"))?;
    require_ids(catalog.kinds.keys(), &root.member("kinds"))?;
    let kinds = root.member("kinds");
    for (id, kind) in &mut catalog.kinds {
        require_distinct_aliases(&kinds.member(id), kind)?;
    }
    require_listed_ids(catalog.scopes.iter().map(|scope| &scope.id), "scopes")?;
    require_listed_ids(catalog.topics.iter().map(|topic| &topic.id), "topics")?;
    require_listed_ids(
        catalog.profiles.iter().map(|profile| &profile.id),
        "profiles",
    )?;
    require_listed_ids(catalog.types.iter().map(|listed| &listed.id), "types")?;
    let types = root.member("types");
    for (index, question_type) in catalog.types.iter().enumerate() {
        require_type_names(&types.entry(index), question_type)?;
    }
    catalog.try_each_template(&mut |at, template| {
        require_id(
            template.values.keys().all(|name| is_name(name)),
            &at.member("values"),
        )
    })
}

/// The ids that are the keys of the map at `holder`.
fn require_ids<'a>(
    mut ids: impl Iterator<Item = &'a String>,
    holder: &MemberPointer<'_>,
) -> Result<(), CatalogError> {
    require_id(ids.all(|id| is_id(id)), holder)
}

/// The ids of the entries of the catalog's list `name`.
fn require_listed_ids<'a>(
    ids: impl Iterator<Item = &'a String>,
    name: &str,
) -> Result<(), CatalogError> {
    let list = MemberPointer::Catalog.member(name);
    let mut seen = BTreeSet::new();
    for (index, id) in ids.enumerate() {
        require_id(
            is_id(id) && seen.insert(id.as_str()),
            &list.entry(index).member("id"),
        )?;
    }
    Ok(())
}

/// The alias names of a kind, compared ignoring ASCII case.
fn require_distinct_aliases(
    at: &MemberPointer<'_>,
    kind: &mut InputKind,
) -> Result<(), CatalogError> {
    require_id(kind.make_aliases_ready(), &at.member("aliases"))
}

/// The profiles, the input names, the wire names and the inputs that the order fills of a question type.
fn require_type_names(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
) -> Result<(), CatalogError> {
    require_each_once(&at.member("profiles"), &question_type.profiles)?;
    require_input_names(&at.member("inputs"), &question_type.inputs)?;
    require_each_once(&at.member("by_order"), &question_type.by_order)
}

/// The list `names` at `at`, which names nothing twice.
fn require_each_once(at: &MemberPointer<'_>, names: &[String]) -> Result<(), CatalogError> {
    let mut seen = BTreeSet::new();
    names
        .iter()
        .enumerate()
        .try_for_each(|(index, name)| require_id(seen.insert(name.as_str()), &at.entry(index)))
}

fn require_input_names(at: &MemberPointer<'_>, inputs: &[TypeInput]) -> Result<(), CatalogError> {
    let mut names = BTreeSet::new();
    let mut path_names = BTreeSet::new();
    let mut query_names = BTreeSet::new();
    for (index, input) in inputs.iter().enumerate() {
        let at = at.entry(index);
        require_id(
            is_name(&input.name) && names.insert(input.name.as_str()),
            &at.member("name"),
        )?;
        if let Some(send) = &input.send {
            let taken_names = match send.part {
                RequestPart::Path => &mut path_names,
                RequestPart::Query => &mut query_names,
            };
            require_wire_names(&at.member("send"), send, taken_names)?;
        }
    }
    Ok(())
}

/// The names of the parameter `send`, unique among the names already `taken` in its part.
fn require_wire_names<'a>(
    at: &MemberPointer<'_>,
    send: &'a WireParameter,
    taken: &mut BTreeSet<&'a str>,
) -> Result<(), CatalogError> {
    require_id(
        is_name(&send.name) && taken.insert(send.name.as_str()),
        &at.member("name"),
    )?;
    send.split.iter().try_for_each(|split| {
        require_id(
            is_name(&split.rest) && taken.insert(split.rest.as_str()),
            &at.member("split").member("rest"),
        )
    })
}

fn require_id(holds: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if holds {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Id, at))
    }
}

/// The set of `names`, added one by one as the entries of an object are.
pub(crate) fn names_in<'a>(names: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
    let mut set = BTreeSet::new();
    set.extend(names);
    set
}

/// Whether `id` is a lower-case letter or a digit, then any of those, `.`, `_` and `-`.
pub(crate) fn is_id(id: &str) -> bool {
    let is_lower_alphanumeric = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    id.len() <= LONGEST_NAME
        && id.bytes().next().is_some_and(is_lower_alphanumeric)
        && id
            .bytes()
            .all(|byte| is_lower_alphanumeric(byte) || matches!(byte, b'.' | b'_' | b'-'))
}

/// Whether `name` is a letter, then letters, digits and `_`: a name of an input, a value or a wire
/// parameter.
pub(crate) fn is_name(name: &str) -> bool {
    name.len() <= LONGEST_NAME
        && name.starts_with(|first: char| first.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
