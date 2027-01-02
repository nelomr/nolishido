// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::amount_unit::unit_of_counted;
use super::input_check::input_text;
use super::input_use_check::{require_counted_inputs, require_input_uses};
use super::kind_check::require_consistent_kinds;
use super::language_check::{require_every_language, texts_by_language};
use super::limit_check::require_limits;
use super::name_check::require_names;
use super::pattern_text::compile_patterns;
use super::placeholder_check::require_matching_placeholders;
use super::reference_check::require_references;
use super::route_check::require_routes;
use super::text_check::require_safe_texts;
use super::type_form_check::require_type_forms;
use super::{
    AnswerBlock, CatalogError, InputKind, KindForm, LanguageText, LanguageTexts, MemberPointer,
    PreviewError, Profile, QuestionType, Template, Topic, TypeInput, ValueFormat,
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
        require_names(&mut catalog.parts)?;
        require_references(&catalog.parts)?;
        require_matching_placeholders(&catalog.parts)?;
        require_type_forms(&catalog.parts)?;
        require_routes(&catalog.parts)?;
        require_input_uses(&catalog.parts)?;
        compile_patterns(&mut catalog.parts.kinds)?;
        require_consistent_kinds(&mut catalog.parts.kinds)?;
        require_counted_inputs(&catalog.parts)?;
        Ok(catalog)
    }

    /// The parts of this catalog, all checked.
    pub(crate) fn parts(&self) -> &CatalogParts {
        &self.parts
    }

    /// The tags of the languages of its texts, as the catalog spells them and in its order.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.parts.languages.iter().map(String::as_str)
    }

    /// The scopes a question can be limited to, in the order of the catalog; none when it declares none.
    pub fn scopes(&self) -> impl Iterator<Item = &Scope> {
        self.parts.scopes.iter()
    }

    /// The language that `asked` gives: the declared one it names, ignoring the case of ASCII letters,
    /// else the first declared one.
    #[must_use]
    pub fn language(&self, asked: &str) -> &str {
        let languages = &self.parts.languages;
        languages
            .iter()
            .find(|language| language.eq_ignore_ascii_case(asked))
            .or(languages.first())
            .map_or("", String::as_str)
    }

    /// The topics, in the order of the catalog.
    pub fn topics(&self) -> impl Iterator<Item = &Topic> {
        self.parts.topics.iter()
    }

    /// The profiles, in the order of the catalog.
    pub fn profiles(&self) -> impl Iterator<Item = &Profile> {
        self.parts.profiles.iter()
    }

    /// The hint of the kind of `input`, one of this catalog, in `language`, one that the catalog declares,
    /// spelled as it spells it; nothing in another one.
    #[must_use]
    pub fn hint(&self, input: &TypeInput, language: &str) -> Option<&str> {
        self.kind_of(input)
            .and_then(|kind| kind.hint.get(language))
            .map(String::as_str)
    }

    /// The help of `input`, one of this catalog, for who asks to read more about its value, in `language`, one
    /// that the catalog declares, spelled as it spells it: its own, else that of its kind; nothing when neither
    /// has one.
    #[must_use]
    pub fn help<'c>(&'c self, input: &'c TypeInput, language: &str) -> Option<&'c str> {
        input
            .help
            .as_ref()
            .or_else(|| self.kind_of(input)?.help.as_ref())?
            .get(language)
            .map(String::as_str)
    }

    /// The name, in `language`, of the unit that the amount `input`, one of this catalog, is given in when what
    /// it counts is sent as `counted`. Nothing when the catalog gives no unit for that text: the amount is then
    /// in the whole unit of what it counts.
    ///
    /// `counted` is the text that [`Catalog::value_text`] gives for the value of what is counted, not a name
    /// that stands for it, and `language` is one that the catalog declares, spelled as it spells it. With any
    /// other text or language, `None` says nothing about the unit.
    #[must_use]
    pub fn unit<'c>(
        &'c self,
        input: &'c TypeInput,
        counted: &str,
        language: &str,
    ) -> Option<&'c str> {
        unit_of_counted(&input.units, &self.parts.kinds, counted)?
            .name
            .get(language)
            .map(String::as_str)
    }

    /// The example of the kind of `input`, one of this catalog; nothing when the kind has none.
    #[must_use]
    pub fn example(&self, input: &TypeInput) -> Option<&str> {
        self.kind_of(input).and_then(|kind| kind.example.as_deref())
    }

    /// The name that stands for `text`, a value that `input`, one of this catalog, would send: the first
    /// alias of its kind, in alphabetical order of the bytes, whose target is `text` and which is not
    /// `text`; nothing when there is none.
    #[must_use]
    pub fn name_of(&self, input: &TypeInput, text: &str) -> Option<&str> {
        self.kind_of(input)?
            .aliases
            .iter()
            .find(|(name, target)| *target == text && *name != text)
            .map(|(name, _)| name.as_str())
    }

    /// The question types, answered and listed only, in the order of the catalog.
    pub fn question_types(&self) -> impl Iterator<Item = &QuestionType> {
        self.parts.types.iter()
    }

    /// The text that `value`, given for `input`, stands for in a request, by the check that
    /// [`build_request`](super::build_request) uses: a value of the kind of the input as it is, an integer
    /// without leading zeros, and the value that a name stands for, ignoring the case of ASCII letters. For
    /// an input that takes a list, the texts of its items joined by a comma. Nothing when the input does not
    /// take `value`.
    ///
    /// It is the whole text, before a request sends it as two parameters or in its path. A request can still
    /// refuse it: `.` or `..` in the path, and one that leaves an empty part when it is cut in two.
    ///
    /// `input` is one of this catalog. Only its kind and its most items matter, so two inputs with the same
    /// ones give the same text.
    #[must_use]
    pub fn value_text(&self, input: &TypeInput, value: &str) -> Option<String> {
        input_text(&self.parts.kinds, input, value)
    }

    /// Whether `input`, one of this catalog, takes numbers: its kind is a decimal or an integer, or is a
    /// pattern whose example, or the value that the example stands for, is ASCII digits with an optional
    /// fraction.
    #[must_use]
    pub fn takes_numbers(&self, input: &TypeInput) -> bool {
        self.kind_of(input).is_some_and(|kind| kind.takes_numbers)
    }

    /// Whether `input`, one of this catalog, takes a choice: its kind is a list of values, whatever they are.
    #[must_use]
    pub fn takes_a_choice(&self, input: &TypeInput) -> bool {
        self.kind_of(input)
            .is_some_and(|kind| matches!(kind.form, KindForm::Choice(_)))
    }

    /// The names that stand for a value of `input`, one of this catalog, as the catalog writes them; none
    /// when its kind has none.
    pub fn value_names(&self, input: &TypeInput) -> impl Iterator<Item = &str> {
        self.kind_of(input)
            .into_iter()
            .flat_map(|kind| kind.aliases.keys())
            .map(String::as_str)
    }

    fn kind_of(&self, input: &TypeInput) -> Option<&InputKind> {
        self.parts.kinds.get(&input.kind)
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
pub struct Scope {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
    pub(crate) keywords: LanguageTexts,
}

impl Scope {
    /// The id of the scope, unique among the scopes of its catalog.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The title of the scope in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn title(&self, language: &str) -> Option<&str> {
        self.title.get(language).map(String::as_str)
    }

    /// The words that name the scope in a question: each language, by its tag, with its words.
    pub fn keywords(&self) -> impl Iterator<Item = (&str, &[String])> {
        texts_by_language(&self.keywords)
    }
}

/// A text of the catalog that people read, given in each language.
pub(crate) enum ReadableText<'a> {
    Plain(&'a LanguageText),
    Template(&'a LanguageText),
    /// The label of a value.
    Label(&'a LanguageText),
    /// What is asked when an input gets no value.
    WhenLeftOut(&'a LanguageText),
    /// More about a value, for who asks to read it.
    Help(&'a LanguageText),
    /// The name of a unit, which is beside a number.
    UnitName(&'a LanguageText),
    /// Keywords, example questions or the words of a reading aid, which a language may have none of.
    List(&'a LanguageTexts),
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
                try_each_template_text(at, template, visit)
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
            let at = kinds.member(id);
            visit(&at.member("hint"), ReadableText::Plain(&kind.hint))?;
            if let Some(help) = &kind.help {
                visit(&at.member("help"), ReadableText::Help(help))?;
            }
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
            visit(&at.member(name), ReadableText::List(words))?;
        }
    }
    if let Some(text) = &input.when_left_out {
        visit(&at.member("when_left_out"), ReadableText::WhenLeftOut(text))?;
    }
    if let Some(help) = &input.help {
        visit(&at.member("help"), ReadableText::Help(help))?;
    }
    let units = at.member("units");
    input
        .units
        .iter()
        .enumerate()
        .try_for_each(|(index, unit)| {
            visit(
                &units.entry(index).member("name"),
                ReadableText::UnitName(&unit.name),
            )
        })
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

/// Gives `visit` the text of the `template` at `at`, then the labels of its values.
fn try_each_template_text<'a>(
    at: &MemberPointer<'_>,
    template: &'a Template,
    visit: Visit<'_, ReadableText<'a>>,
) -> Result<(), CatalogError> {
    visit(&at.member("text"), ReadableText::Template(&template.text))?;
    let values = at.member("values");
    for (name, value) in &template.values {
        if let Some(label) = &value.label {
            visit(
                &values.member(name).member("label"),
                ReadableText::Label(label),
            )?;
        }
    }
    Ok(())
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
