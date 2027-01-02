// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};

use super::name_check::names_in;
use super::{
    CatalogError, CatalogFault, CatalogParts, MemberPointer, QuestionType, TemplateValue,
    ValueFormat,
};

/// The words an answer prints on its own.
const FIXED_WORDS: [&str; 5] = ["yes", "no", "none", "not_available", "list_separator"];

/// Accepts a catalog that declares the fixed words and everything its members name.
///
/// # Errors
///
/// [`CatalogFault::Reference`] at the words when a fixed one is missing, else at the member that names
/// what the catalog does not declare.
pub(crate) fn require_references(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let root = MemberPointer::Catalog;
    require_declared(
        FIXED_WORDS
            .iter()
            .all(|word| catalog.words.contains_key(*word)),
        &root.member("words"),
    )?;
    let declared = DeclaredIds::of(catalog);
    let types = root.member("types");
    for (index, question_type) in catalog.types.iter().enumerate() {
        let at = types.entry(index);
        declared.require_type_headings(&at, question_type)?;
        require_type_inputs(&at, question_type, catalog)?;
    }
    catalog.try_each_template(&mut |at, template| {
        let values = at.member("values");
        template
            .values
            .iter()
            .try_for_each(|(name, value)| require_value(&values.member(name), value, catalog))
    })
}

/// The ids of the lists a question type names entries of.
struct DeclaredIds<'a> {
    topics: BTreeSet<&'a str>,
    profiles: BTreeSet<&'a str>,
    scopes: BTreeSet<&'a str>,
}

impl<'a> DeclaredIds<'a> {
    fn of(catalog: &'a CatalogParts) -> Self {
        Self {
            topics: names_in(catalog.topics.iter().map(|topic| topic.id.as_str())),
            profiles: names_in(catalog.profiles.iter().map(|profile| profile.id.as_str())),
            scopes: names_in(catalog.scopes.iter().map(|scope| scope.id.as_str())),
        }
    }

    /// The topic, the scope and the profiles of a question type.
    fn require_type_headings(
        &self,
        at: &MemberPointer<'_>,
        question_type: &QuestionType,
    ) -> Result<(), CatalogError> {
        require_declared(
            self.topics.contains(question_type.topic.as_str()),
            &at.member("topic"),
        )?;
        question_type.scope.iter().try_for_each(|scope| {
            require_declared(self.scopes.contains(scope.as_str()), &at.member("scope"))
        })?;
        require_each_declared(
            &at.member("profiles"),
            &question_type.profiles,
            &self.profiles,
        )
    }
}

/// The kinds of the inputs of a question type and of their units, and the inputs that others of them, its order
/// and its refusal rules name.
fn require_type_inputs(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
    catalog: &CatalogParts,
) -> Result<(), CatalogError> {
    let names = names_in(question_type.inputs.iter().map(|input| input.name.as_str()));
    let inputs = at.member("inputs");
    for (index, input) in question_type.inputs.iter().enumerate() {
        let at = inputs.entry(index);
        require_declared(catalog.kinds.contains_key(&input.kind), &at.member("kind"))?;
        require_declared(
            input.counts().is_none_or(|counted| names.contains(counted)),
            &at.member("counts"),
        )?;
        let units = at.member("units");
        for (index, unit) in input.units.iter().enumerate() {
            let at = units.entry(index);
            require_key(unit.of.as_ref(), &catalog.kinds, &at.member("of"))?;
        }
    }
    require_each_declared(&at.member("by_order"), &question_type.by_order, &names)?;
    let refusals = at.member("refusals");
    for (index, rule) in question_type.refusals.iter().enumerate() {
        require_declared(
            names.contains(rule.input.as_str()),
            &refusals.entry(index).member("over").member("input"),
        )?;
    }
    Ok(())
}

/// The list `named` at `at`, all of it among the names `declared`.
fn require_each_declared(
    at: &MemberPointer<'_>,
    named: &[String],
    declared: &BTreeSet<&str>,
) -> Result<(), CatalogError> {
    named.iter().enumerate().try_for_each(|(index, name)| {
        require_declared(declared.contains(name.as_str()), &at.entry(index))
    })
}

/// The words and the table of a template value.
fn require_value(
    at: &MemberPointer<'_>,
    value: &TemplateValue,
    catalog: &CatalogParts,
) -> Result<(), CatalogError> {
    let (unit, table) = match &value.format {
        ValueFormat::Text { unit } => (unit.as_ref(), None),
        ValueFormat::Words { table } => (None, table.as_ref()),
        ValueFormat::Name(table) | ValueFormat::List(Some(table)) => (None, Some(&table.id)),
        ValueFormat::List(None) | ValueFormat::Flag | ValueFormat::Group(_) => (None, None),
    };
    require_key(value.null_word.as_ref(), &catalog.words, &at.member("null"))?;
    require_key(unit, &catalog.words, &at.member("unit"))?;
    require_key(table, &catalog.tables, &at.member("table"))
}

/// The id a member names, when it names one, among the keys of `declared`.
fn require_key<T>(
    id: Option<&String>,
    declared: &BTreeMap<String, T>,
    at: &MemberPointer<'_>,
) -> Result<(), CatalogError> {
    require_declared(id.is_none_or(|id| declared.contains_key(id)), at)
}

fn require_declared(is_declared: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if is_declared {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Reference, at))
    }
}
