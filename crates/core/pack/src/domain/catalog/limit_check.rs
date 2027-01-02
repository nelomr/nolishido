// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::iter;

use super::checked_catalog::ReadableText;
use super::{
    AnswerBlock, CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, LanguageTexts,
    MemberPointer, QuestionType,
};

/// The most kinds a catalog holds.
const MOST_KINDS: usize = 100;

/// The most entries any other list or map holds.
const MOST_ENTRIES: usize = 1_000;

/// The most characters all the texts to match with patterns add up to.
const MOST_CHARACTERS_TO_MATCH: usize = 65_536;

/// The most characters all the keywords, the words of the reading aids and the alias names add up to.
const MOST_CHARACTERS_OF_WORDS: usize = 1_048_576;

/// The most JSON values a catalog holds, or a response, itself included.
pub(crate) const MOST_VALUES: usize = 100_000;

/// Accepts a catalog that holds no more JSON values than [`MOST_VALUES`], as `is_over_limit` says,
/// before anything is built from them.
///
/// # Errors
///
/// [`CatalogFault::Limit`] at the whole catalog.
pub(crate) fn require_bounded_values(is_over_limit: bool) -> Result<(), CatalogError> {
    if is_over_limit {
        Err(CatalogError::at_pointer(
            CatalogFault::Limit,
            &MemberPointer::Catalog,
        ))
    } else {
        Ok(())
    }
}

/// Accepts a catalog whose lists, maps, texts to match and words are within their limits.
///
/// # Errors
///
/// [`CatalogFault::Limit`] at the list or map over its limit, at the kinds for the texts to match, or at
/// the whole catalog for the words.
pub(crate) fn require_limits(catalog: &CatalogParts) -> Result<(), CatalogError> {
    require_bounded_parts(catalog)?;
    catalog
        .types
        .iter()
        .enumerate()
        .try_for_each(|(index, question_type)| {
            let types = MemberPointer::Catalog.member("types");
            require_bounded_type(&types.entry(index), question_type)
        })?;
    catalog.try_each_template(&mut |at, template| {
        require_at_most(MOST_ENTRIES, template.values.len(), &at.member("values"))
    })?;
    catalog.try_each_text(&mut |at, text| require_bounded_text(at, &text))?;
    require_bounded_matching(catalog)?;
    require_at_most(
        MOST_CHARACTERS_OF_WORDS,
        characters_of_words(catalog),
        &MemberPointer::Catalog,
    )
}

/// The lists and maps of the catalog itself, its tables and its kinds.
fn require_bounded_parts(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let root = MemberPointer::Catalog;
    require_at_most(MOST_KINDS, catalog.kinds.len(), &root.member("kinds"))?;
    for (name, entries) in [
        ("languages", catalog.languages.len()),
        ("words", catalog.words.len()),
        ("tables", catalog.tables.len()),
        ("scopes", catalog.scopes.len()),
        ("topics", catalog.topics.len()),
        ("profiles", catalog.profiles.len()),
        ("types", catalog.types.len()),
    ] {
        require_at_most(MOST_ENTRIES, entries, &root.member(name))?;
    }
    let tables = root.member("tables");
    for (id, table) in &catalog.tables {
        require_at_most(MOST_ENTRIES, table.len(), &tables.member(id))?;
    }
    let kinds = root.member("kinds");
    for (id, kind) in &catalog.kinds {
        require_bounded_kind(&kinds.member(id), kind)?;
    }
    Ok(())
}

fn require_bounded_kind(at: &MemberPointer<'_>, kind: &InputKind) -> Result<(), CatalogError> {
    if let KindForm::Choice(values) = &kind.form {
        require_at_most(MOST_ENTRIES, values.listed().len(), &at.member("values"))?;
    }
    require_at_most(MOST_ENTRIES, kind.aliases.len(), &at.member("aliases"))
}

/// The lists of a question type, of its inputs and of its refusal rules.
fn require_bounded_type(
    at: &MemberPointer<'_>,
    question_type: &QuestionType,
) -> Result<(), CatalogError> {
    for (name, entries) in [
        ("profiles", question_type.profiles.len()),
        ("inputs", question_type.inputs.len()),
        ("by_order", question_type.by_order.len()),
        ("routes", question_type.routes.len()),
        ("refusals", question_type.refusals.len()),
    ] {
        require_at_most(MOST_ENTRIES, entries, &at.member(name))?;
    }
    let inputs = at.member("inputs");
    for (index, input) in question_type.inputs.iter().enumerate() {
        let at = inputs.entry(index);
        require_at_most(MOST_ENTRIES, input.units.len(), &at.member("units"))?;
    }
    require_bounded_answer(at, question_type.answer.as_deref().unwrap_or_default())?;
    let refusals = at.member("refusals");
    for (index, rule) in question_type.refusals.iter().enumerate() {
        require_bounded_answer(&refusals.entry(index), &rule.answer)?;
    }
    Ok(())
}

/// The `answer` of the question type or the refusal rule at `holder`.
fn require_bounded_answer(
    holder: &MemberPointer<'_>,
    answer: &[AnswerBlock],
) -> Result<(), CatalogError> {
    require_at_most(MOST_ENTRIES, answer.len(), &holder.member("answer"))
}

/// The languages of a text and, in a list of texts, the texts of each language.
fn require_bounded_text(
    at: &MemberPointer<'_>,
    text: &ReadableText<'_>,
) -> Result<(), CatalogError> {
    match text {
        ReadableText::Plain(text)
        | ReadableText::Template(text)
        | ReadableText::Label(text)
        | ReadableText::WhenLeftOut(text)
        | ReadableText::Help(text)
        | ReadableText::UnitName(text) => require_at_most(MOST_ENTRIES, text.len(), at),
        ReadableText::List(texts) => {
            require_at_most(MOST_ENTRIES, texts.len(), at)?;
            texts.iter().try_for_each(|(language, texts)| {
                require_at_most(MOST_ENTRIES, texts.len(), &at.member(language))
            })
        }
    }
}

fn require_bounded_matching(catalog: &CatalogParts) -> Result<(), CatalogError> {
    let characters = catalog
        .kinds
        .values()
        .filter(|kind| matches!(kind.form, KindForm::Pattern(_)))
        .map(characters_to_match)
        .sum();
    require_at_most(
        MOST_CHARACTERS_TO_MATCH,
        characters,
        &MemberPointer::Catalog.member("kinds"),
    )
}

/// The characters of the example, the alias names and the alias targets of `kind`.
fn characters_to_match(kind: &InputKind) -> usize {
    kind.example
        .iter()
        .chain(kind.aliases.keys())
        .chain(kind.aliases.values())
        .map(|text| text.chars().count())
        .sum()
}

/// The characters of the keywords, the words of the reading aids and the alias names of `catalog`.
fn characters_of_words(catalog: &CatalogParts) -> usize {
    let of_scopes = catalog.scopes.iter().map(|scope| &scope.keywords);
    let of_types = catalog.types.iter().flat_map(word_lists);
    of_scopes
        .chain(of_types)
        .flat_map(|words| words.values().flatten())
        .chain(catalog.kinds.values().flat_map(|kind| kind.aliases.keys()))
        .map(|word| word.chars().count())
        .sum()
}

/// The keywords of `question_type` and the words of the reading aids of its inputs.
fn word_lists(question_type: &QuestionType) -> impl Iterator<Item = &LanguageTexts> {
    let of_inputs = question_type
        .inputs
        .iter()
        .flat_map(|input| input.marks.iter().chain(&input.not_beside));
    iter::once(&question_type.keywords).chain(of_inputs)
}

fn require_at_most(
    limit: usize,
    amount: usize,
    at: &MemberPointer<'_>,
) -> Result<(), CatalogError> {
    if amount > limit {
        Err(CatalogError::at_pointer(CatalogFault::Limit, at))
    } else {
        Ok(())
    }
}
