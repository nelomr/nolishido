// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::input_use_check::require_input_uses;
use super::kind_check::require_consistent_kinds;
use super::language_check::require_every_language;
use super::limit_check::require_limits;
use super::name_check::require_names;
use super::pattern_text::compile_patterns;
use super::placeholder_check::require_matching_placeholders;
use super::reference_check::require_references;
use super::route_check::require_routes;
use super::text_check::require_safe_texts;
use super::type_form_check::require_type_forms;
use super::{
    AnswerBlock, CatalogError, InputKind, LanguageText, LanguageTexts, MemberPointer, PreviewError,
    QuestionType, Template, TypeInput, ValueFormat,
};

/// A catalog that passed every check; built only by `parse_catalog`.
#[derive(Debug)]
pub struct Catalog {
    parts: CatalogParts,
}

impl Catalog {
    /// The catalog of `parts`, checked rule by rule. The limits come first, so no later rule works
    /// on more than they allow; then each rule may rely on the ones before it.
    ///
    /// # Errors
    ///
    /// [`CatalogError`] with the first fault, each rule going over the whole catalog before the next.
    pub(crate) fn new(parts: CatalogParts) -> Result<Self, CatalogError> {
        let mut catalog = Self { parts };
        require_limits(&catalog.parts)?;
        require_every_language(&catalog.parts)?;
        require_safe_texts(&catalog.parts)?;
        require_names(&catalog.parts)?;
        require_references(&catalog.parts)?;
        require_matching_placeholders(&catalog.parts)?;
        require_type_forms(&catalog.parts)?;
        require_routes(&catalog.parts)?;
        require_input_uses(&catalog.parts)?;
        compile_patterns(&mut catalog.parts.kinds)?;
        require_consistent_kinds(&catalog.parts)?;
        Ok(catalog)
    }

    /// The parts of this catalog, all checked.
    pub(crate) fn parts(&self) -> &CatalogParts {
        &self.parts
    }
}

/// The question type `type_id` of `catalog`, when it can be answered.
///
/// # Errors
///
/// [`PreviewError::UnknownType`] when the catalog has no such type, and [`PreviewError::ListedOnly`]
/// when the type answers nothing.
pub(crate) fn answered_type<'a>(
    catalog: &'a Catalog,
    type_id: &str,
) -> Result<&'a QuestionType, PreviewError> {
    let question_type = catalog
        .parts()
        .types
        .iter()
        .find(|question_type| question_type.id == type_id)
        .ok_or(PreviewError::UnknownType)?;
    if question_type.listed_only {
        return Err(PreviewError::ListedOnly);
    }
    Ok(question_type)
}

/// The parts of a catalog, not checked yet.
#[derive(Debug)]
pub(crate) struct CatalogParts {
    pub(crate) languages: Vec<String>,
    pub(crate) words: BTreeMap<String, LanguageText>,
    pub(crate) tables: BTreeMap<String, BTreeMap<String, LanguageText>>,
    pub(crate) kinds: BTreeMap<String, InputKind>,
    pub(crate) scopes: Vec<Scope>,
    pub(crate) topics: Vec<Topic>,
    pub(crate) profiles: Vec<Profile>,
    pub(crate) types: Vec<QuestionType>,
}

/// A part of the subject that a question can be limited to.
#[derive(Debug)]
pub(crate) struct Scope {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
    pub(crate) keywords: LanguageTexts,
}

/// A heading that question types are listed under.
#[derive(Debug)]
pub(crate) struct Topic {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
}

/// A kind of user that question types are chosen for.
#[derive(Debug)]
pub(crate) struct Profile {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
    pub(crate) description: LanguageText,
}

/// A text of the catalog that people read, given in each language.
pub(crate) enum ReadableText<'a> {
    Plain(&'a LanguageText),
    Template(&'a LanguageText),
    List(&'a LanguageTexts),
    /// The words of a reading aid, which a language may have none of.
    AidWords(&'a LanguageTexts),
}

/// What a check does with a member of the catalog, given where the member is.
type Visit<'v, T> = &'v mut dyn FnMut(&MemberPointer<'_>, T) -> Result<(), CatalogError>;

impl CatalogParts {
    /// Gives `visit` every text people read, until one is refused.
    pub(crate) fn try_each_text<'a>(
        &'a self,
        visit: Visit<'_, ReadableText<'a>>,
    ) -> Result<(), CatalogError> {
        self.try_each_shared_text(visit)?;
        self.try_each_list_text(visit)?;
        self.try_each_type_text(visit)?;
        self.try_each_block(&mut |at, block| {
            block
                .rows
                .iter()
                .filter_map(|rows| rows.unavailable.as_ref())
                .try_for_each(|text| visit(&at.member("unavailable"), ReadableText::Plain(text)))?;
            try_each_template_of(at, &block.template, &mut |at, template| {
                visit(&at.member("text"), ReadableText::Template(&template.text))
            })
        })
    }

    /// Gives `visit` every template of an answer or a refusal, the ones of groups included, until
    /// one is refused. The place is the block or the value that holds the template.
    pub(crate) fn try_each_template<'a>(
        &'a self,
        visit: Visit<'_, &'a Template>,
    ) -> Result<(), CatalogError> {
        self.try_each_block(&mut |at, block| try_each_template_of(at, &block.template, visit))
    }

    /// The texts of the words, the tables and the kinds.
    fn try_each_shared_text<'a>(
        &'a self,
        visit: Visit<'_, ReadableText<'a>>,
    ) -> Result<(), CatalogError> {
        let root = MemberPointer::Catalog;
        let words = root.member("words");
        for (id, text) in &self.words {
            visit(&words.member(id), ReadableText::Plain(text))?;
        }
        let tables = root.member("tables");
        for (id, table) in &self.tables {
            let table_at = tables.member(id);
            for (key, text) in table {
                visit(&table_at.member(key), ReadableText::Plain(text))?;
            }
        }
        let kinds = root.member("kinds");
        for (id, kind) in &self.kinds {
            visit(
                &kinds.member(id).member("hint"),
                ReadableText::Plain(&kind.hint),
            )?;
        }
        Ok(())
    }

    /// The texts of the scopes, the topics and the profiles.
    fn try_each_list_text<'a>(
        &'a self,
        visit: Visit<'_, ReadableText<'a>>,
    ) -> Result<(), CatalogError> {
        let root = MemberPointer::Catalog;
        let scopes = root.member("scopes");
        for (index, scope) in self.scopes.iter().enumerate() {
            let at = scopes.entry(index);
            visit(&at.member("title"), ReadableText::Plain(&scope.title))?;
            visit(&at.member("keywords"), ReadableText::List(&scope.keywords))?;
        }
        let topics = root.member("topics");
        for (index, topic) in self.topics.iter().enumerate() {
            visit(
                &topics.entry(index).member("title"),
                ReadableText::Plain(&topic.title),
            )?;
        }
        let profiles = root.member("profiles");
        for (index, profile) in self.profiles.iter().enumerate() {
            let at = profiles.entry(index);
            visit(&at.member("title"), ReadableText::Plain(&profile.title))?;
            visit(
                &at.member("description"),
                ReadableText::Plain(&profile.description),
            )?;
        }
        Ok(())
    }

    /// The texts of the question types but those of their blocks.
    fn try_each_type_text<'a>(
        &'a self,
        visit: Visit<'_, ReadableText<'a>>,
    ) -> Result<(), CatalogError> {
        let types = MemberPointer::Catalog.member("types");
        for (index, question_type) in self.types.iter().enumerate() {
            let at = types.entry(index);
            visit(
                &at.member("title"),
                ReadableText::Plain(&question_type.title),
            )?;
            visit(
                &at.member("examples"),
                ReadableText::List(&question_type.examples),
            )?;
            visit(
                &at.member("keywords"),
                ReadableText::List(&question_type.keywords),
            )?;
            let inputs = at.member("inputs");
            for (index, input) in question_type.inputs.iter().enumerate() {
                try_each_input_text(&inputs.entry(index), input, visit)?;
            }
        }
        Ok(())
    }

    /// Gives `visit` every block of the answers and the refusals, until one is refused.
    fn try_each_block<'a>(&'a self, visit: Visit<'_, &'a AnswerBlock>) -> Result<(), CatalogError> {
        let types = MemberPointer::Catalog.member("types");
        for (index, question_type) in self.types.iter().enumerate() {
            let at = types.entry(index);
            try_each_block_of(
                &at.member("answer"),
                question_type.answer.as_deref().unwrap_or_default(),
                visit,
            )?;
            let refusals = at.member("refusals");
            for (index, rule) in question_type.refusals.iter().enumerate() {
                let at = refusals.entry(index);
                try_each_block_of(&at.member("answer"), &rule.answer, visit)?;
            }
        }
        Ok(())
    }
}

/// Gives `visit` the texts of the `input` at `at`.
fn try_each_input_text<'a>(
    at: &MemberPointer<'_>,
    input: &'a TypeInput,
    visit: Visit<'_, ReadableText<'a>>,
) -> Result<(), CatalogError> {
    visit(
        &at.member("description"),
        ReadableText::Plain(&input.description),
    )?;
    for (name, words) in [("marks", &input.marks), ("not_beside", &input.not_beside)] {
        if let Some(words) = words {
            visit(&at.member(name), ReadableText::AidWords(words))?;
        }
    }
    Ok(())
}

fn try_each_block_of<'a>(
    at: &MemberPointer<'_>,
    blocks: &'a [AnswerBlock],
    visit: Visit<'_, &'a AnswerBlock>,
) -> Result<(), CatalogError> {
    blocks
        .iter()
        .enumerate()
        .try_for_each(|(index, block)| visit(&at.entry(index), block))
}

/// Gives `visit` the `template` at `at`, then the ones of its groups.
fn try_each_template_of<'a>(
    at: &MemberPointer<'_>,
    template: &'a Template,
    visit: Visit<'_, &'a Template>,
) -> Result<(), CatalogError> {
    visit(at, template)?;
    let values = at.member("values");
    for (name, value) in &template.values {
        if let ValueFormat::Group(group) = &value.format {
            try_each_template_of(&values.member(name), group, visit)?;
        }
    }
    Ok(())
}
