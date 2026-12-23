// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::checked_catalog::ReadableText;
use super::hidden_character_ranges::HIDDEN_CHARACTER_RANGES;
use super::placeholder_check::placeholders;
use super::{CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, MemberPointer};

/// The most characters of a text.
const LONGEST_TEXT: usize = 1_000;

/// Accepts a catalog whose texts, choices, aliases, table keys and examples are safe to show, and whose
/// words of a reading aid each have a letter or a digit.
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
        ReadableText::Plain(text) => text.iter().try_for_each(|(language, text)| {
            require_text(is_safe_text(text), &at.member(language))
        }),
        ReadableText::Template(text) => text.iter().try_for_each(|(language, text)| {
            require_text(is_safe_template(text), &at.member(language))
        }),
        ReadableText::List(texts) => texts.iter().try_for_each(|(language, texts)| {
            require_safe_list(&at.member(language), texts, is_safe_text)
        }),
        ReadableText::AidWords(words) => words.iter().try_for_each(|(language, words)| {
            require_safe_list(&at.member(language), words, is_aid_word)
        }),
    }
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

/// Whether `word`, of a reading aid, is safe to show and has a letter or a digit.
fn is_aid_word(word: &str) -> bool {
    is_safe_text(word) && has_letter_or_digit(word)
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

/// Whether `character` is invisible, by Unicode 17.0: a control, format, line-separator or
/// paragraph-separator character, another one of the property `Default_Ignorable_Code_Point`, a mark that
/// only stacks letters or joins digits, or one of the few others that show nothing, such as U+2800. A later
/// version may add others.
///
/// White space such as U+00A0 is not in it: without that character, two words would become one. A tab and a
/// line break are in it, as control characters.
///
/// ```
/// use nolishido_pack::is_hidden_character;
///
/// assert!(is_hidden_character('\u{200D}'));
/// assert!(!is_hidden_character('\u{A0}'));
/// ```
#[must_use]
pub fn is_hidden_character(character: char) -> bool {
    // Most characters are ASCII, which has no invisible character but its controls: they skip the search.
    if character.is_ascii() {
        return character.is_control();
    }
    let candidate = HIDDEN_CHARACTER_RANGES.partition_point(|range| *range.end() < character);
    character.is_control()
        || HIDDEN_CHARACTER_RANGES
            .get(candidate)
            .is_some_and(|range| range.contains(&character))
}
