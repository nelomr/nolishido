// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::checked_catalog::ReadableText;
use super::placeholder_check::placeholders;
use super::{
    CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, LanguageText, MemberPointer,
    is_hidden_character,
};

/// The most characters of a text.
const LONGEST_TEXT: usize = 1_000;

/// The most characters of the label of a value.
const LONGEST_LABEL: usize = 100;

/// The most characters of the text of what is asked when an input gets no value.
const LONGEST_WHEN_LEFT_OUT: usize = 200;

/// The most characters of a help.
const LONGEST_HELP: usize = 200;

/// The most characters of the name of a unit.
const LONGEST_UNIT_NAME: usize = 40;

/// Accepts a catalog whose texts, choices, aliases, table keys and examples are safe to show, and whose
/// keywords, example questions and words of the reading aids each have a letter. A label of a value, a text
/// of what is asked when an input gets no value, a help and the name of a unit have one too and are short; the
/// name of a unit also begins with it and does not end with a space.
///
/// # Errors
///
/// [`CatalogFault::Text`] at the text, or at the map that holds it when it is a key.
pub(crate) fn require_safe_texts(catalog: &CatalogParts) -> Result<(), CatalogError> {
    catalog.try_each_text(&mut |at, text| require_safe_languages(at, &text))?;
    let root = MemberPointer::Catalog;
    let tables = root.member("tables");
    for (id, table) in &catalog.tables {
        let at = tables.member(id);
        for key in table.keys() {
            require_text(is_safe_text(key), &at)?;
        }
    }
    let kinds = root.member("kinds");
    for (id, kind) in &catalog.kinds {
        require_safe_kind(&kinds.member(id), kind)?;
    }
    Ok(())
}

/// A text people read, in each of its languages.
fn require_safe_languages(
    at: &MemberPointer<'_>,
    text: &ReadableText<'_>,
) -> Result<(), CatalogError> {
    match text {
        ReadableText::Plain(text) => require_each_language(at, text, is_safe_text),
        ReadableText::Template(text) => require_each_language(at, text, is_safe_template),
        ReadableText::Label(text) => {
            require_each_language(at, text, |text| is_short_wording(text, LONGEST_LABEL))
        }
        ReadableText::WhenLeftOut(text) => require_each_language(at, text, |text| {
            is_short_wording(text, LONGEST_WHEN_LEFT_OUT)
        }),
        ReadableText::Help(text) => {
            require_each_language(at, text, |text| is_short_wording(text, LONGEST_HELP))
        }
        ReadableText::UnitName(text) => require_each_language(at, text, is_unit_name),
        ReadableText::List(texts) => texts.iter().try_for_each(|(language, texts)| {
            require_safe_list(&at.member(language), texts, is_safe_wording)
        }),
    }
}

/// A text given once in each language, each of them safe as `is_safe` says.
fn require_each_language(
    at: &MemberPointer<'_>,
    text: &LanguageText,
    is_safe: fn(&str) -> bool,
) -> Result<(), CatalogError> {
    text.iter()
        .try_for_each(|(language, text)| require_text(is_safe(text), &at.member(language)))
}

/// The choices, the example and the aliases of a kind.
fn require_safe_kind(at: &MemberPointer<'_>, kind: &InputKind) -> Result<(), CatalogError> {
    if let KindForm::Choice(values) = &kind.form {
        require_safe_list(&at.member("values"), values.listed(), is_safe_text)?;
    }
    if let Some(example) = &kind.example {
        require_text(is_safe_text(example), &at.member("example"))?;
    }
    let aliases = at.member("aliases");
    for (name, target) in &kind.aliases {
        require_text(is_safe_text(name), &aliases)?;
        require_text(is_safe_text(target), &aliases.member(name))?;
    }
    Ok(())
}

fn require_safe_list(
    at: &MemberPointer<'_>,
    texts: &[String],
    is_safe: fn(&str) -> bool,
) -> Result<(), CatalogError> {
    texts
        .iter()
        .enumerate()
        .try_for_each(|(index, text)| require_text(is_safe(text), &at.entry(index)))
}

fn require_text(is_safe: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if is_safe {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Text, at))
    }
}

/// Whether `words` is safe to show and has a letter of any script.
fn is_safe_wording(words: &str) -> bool {
    is_safe_text(words) && words.chars().any(char::is_alphabetic)
}

/// Whether `words` has `longest` characters at most, is safe to show and has a letter.
fn is_short_wording(words: &str, longest: usize) -> bool {
    words.chars().count() <= longest && is_safe_wording(words)
}

/// Whether `name` can stand beside a number: it is short, begins with a letter that is no number itself and
/// does not end with a space. Beside `1`, `000 sheets` would read as `1 000 sheets`.
fn is_unit_name(name: &str) -> bool {
    is_short_wording(name, LONGEST_UNIT_NAME)
        && name.starts_with(|first: char| first.is_alphabetic() && !first.is_numeric())
        && !name.ends_with(' ')
}

/// Whether some character of `text` is a letter or a digit of any script.
pub(crate) fn has_letter_or_digit(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

/// Whether `text` has a length and characters that are safe to show, and no brace.
pub(crate) fn is_safe_text(text: &str) -> bool {
    is_showable(text) && !text.contains(['{', '}'])
}

/// Whether `text` is safe to show and each of its braces is part of a placeholder.
fn is_safe_template(text: &str) -> bool {
    is_showable(text) && placeholders(text).is_some()
}

fn is_showable(text: &str) -> bool {
    (1..=LONGEST_TEXT).contains(&text.chars().count()) && text.chars().all(is_plain_character)
}

/// Whether `character` is U+0020 or one that is neither invisible nor white space.
pub(crate) fn is_plain_character(character: char) -> bool {
    character == ' ' || !(is_hidden_character(character) || character.is_whitespace())
}
