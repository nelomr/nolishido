// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::checked_catalog::ReadableText;
use super::hidden_character_ranges::HIDDEN_CHARACTER_RANGES;
use super::placeholder_check::placeholders;
use super::{CatalogError, CatalogFault, CatalogParts, InputKind, KindForm, MemberPointer};

/// The most characters of a text.
const LONGEST_TEXT: usize = 1_000;

/// Whether a text may hold the two joiners (U+200C and U+200D) that some languages write inside words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Joiners {
    Allowed,
    Refused,
}

/// Accepts a catalog whose texts, choices, aliases, table keys and examples are safe to show.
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
            require_text(is_safe_text(key, Joiners::Refused), &at)?;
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
            require_text(is_safe_text(text, Joiners::Allowed), &at.member(language))
        }),
        ReadableText::Template(text) => text.iter().try_for_each(|(language, text)| {
            require_text(is_safe_template(text), &at.member(language))
        }),
        ReadableText::List(texts) => texts.iter().try_for_each(|(language, texts)| {
            require_safe_list(&at.member(language), texts, Joiners::Allowed)
        }),
    }
}

/// The choices, the example and the aliases of a kind.
fn require_safe_kind(at: &MemberPointer<'_>, kind: &InputKind) -> Result<(), CatalogError> {
    if let KindForm::Choice(values) = &kind.form {
        require_safe_list(&at.member("values"), values, Joiners::Refused)?;
    }
    if let Some(example) = &kind.example {
        require_text(
            is_safe_text(example, Joiners::Refused),
            &at.member("example"),
        )?;
    }
    let aliases = at.member("aliases");
    for (name, target) in &kind.aliases {
        require_text(is_safe_text(name, Joiners::Allowed), &aliases)?;
        require_text(
            is_safe_text(target, Joiners::Refused),
            &aliases.member(name),
        )?;
    }
    Ok(())
}

fn require_safe_list(
    at: &MemberPointer<'_>,
    texts: &[String],
    joiners: Joiners,
) -> Result<(), CatalogError> {
    texts
        .iter()
        .enumerate()
        .try_for_each(|(index, text)| require_text(is_safe_text(text, joiners), &at.entry(index)))
}

fn require_text(is_safe: bool, at: &MemberPointer<'_>) -> Result<(), CatalogError> {
    if is_safe {
        Ok(())
    } else {
        Err(CatalogError::at_pointer(CatalogFault::Text, at))
    }
}

/// Whether `text` has a length and characters that are safe to show, and no brace.
pub(crate) fn is_safe_text(text: &str, joiners: Joiners) -> bool {
    is_showable(text, joiners) && !text.contains(['{', '}'])
}

/// Whether `text` is safe to show and each of its braces is part of a placeholder.
fn is_safe_template(text: &str) -> bool {
    is_showable(text, Joiners::Allowed) && placeholders(text).is_some()
}

fn is_showable(text: &str, joiners: Joiners) -> bool {
    (1..=LONGEST_TEXT).contains(&text.chars().count())
        && text
            .chars()
            .all(|character| !is_hidden(character) || is_allowed_joiner(character, joiners))
}

/// Whether `character` is a control, format, line-separator or paragraph-separator character.
pub(crate) fn is_hidden(character: char) -> bool {
    character.is_control()
        || HIDDEN_CHARACTER_RANGES
            .iter()
            .any(|range| range.contains(&character))
}

fn is_allowed_joiner(character: char, joiners: Joiners) -> bool {
    joiners == Joiners::Allowed && matches!(character, '\u{200C}' | '\u{200D}')
}
