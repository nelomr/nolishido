// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};

use super::checked_catalog::ReadableText;
use super::{CatalogError, CatalogFault, CatalogParts, MemberPointer};

/// The most characters of a language tag.
const LONGEST_TAG: usize = 35;

/// One text in each language, by language tag.
pub(crate) type LanguageText = BTreeMap<String, String>;

/// A list of texts in each language, by language tag.
pub(crate) type LanguageTexts = BTreeMap<String, Vec<String>>;

/// Each language of `texts`, by its tag, with its texts.
pub(crate) fn texts_by_language(texts: &LanguageTexts) -> impl Iterator<Item = (&str, &[String])> {
    texts
        .iter()
        .map(|(language, texts)| (language.as_str(), texts.as_slice()))
}

/// Accepts a catalog that declares distinct language tags and gives every text in exactly those.
///
/// # Errors
///
/// [`CatalogFault::Language`] at the tag that is malformed or repeated, at the list when it is empty,
/// else at the text that lacks a language or holds another one.
pub(crate) fn require_every_language(catalog: &CatalogParts) -> Result<(), CatalogError> {
    require_distinct_tags(&catalog.languages)?;
    catalog.try_each_text(&mut |at, text| {
        let holds_the_languages = match text {
            ReadableText::Plain(text)
            | ReadableText::Template(text)
            | ReadableText::Label(text)
            | ReadableText::WhenLeftOut(text)
            | ReadableText::Help(text)
            | ReadableText::UnitName(text) => holds_exactly(text, &catalog.languages),
            ReadableText::List(texts) => holds_exactly(texts, &catalog.languages),
        };
        if holds_the_languages {
            Ok(())
        } else {
            Err(CatalogError::at_pointer(CatalogFault::Language, at))
        }
    })
}

fn require_distinct_tags(languages: &[String]) -> Result<(), CatalogError> {
    let at = MemberPointer::Catalog.member("languages");
    if languages.is_empty() {
        return Err(CatalogError::at_pointer(CatalogFault::Language, &at));
    }
    let mut seen = BTreeSet::new();
    for (index, tag) in languages.iter().enumerate() {
        if !is_language_tag(tag) || !seen.insert(tag.to_ascii_lowercase()) {
            return Err(CatalogError::at_pointer(
                CatalogFault::Language,
                &at.entry(index),
            ));
        }
    }
    Ok(())
}

/// Whether `tag` is a subtag of 2 or 3 letters, then any of 2 to 8 letters or digits, each after `-`,
/// of [`LONGEST_TAG`] characters at most.
fn is_language_tag(tag: &str) -> bool {
    let mut subtags = tag.split('-');
    let starts_with_language = subtags.next().is_some_and(|subtag| {
        (2..=3).contains(&subtag.len()) && subtag.bytes().all(|byte| byte.is_ascii_alphabetic())
    });
    tag.len() <= LONGEST_TAG
        && starts_with_language
        && subtags.all(|subtag| {
            (2..=8).contains(&subtag.len())
                && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
}

/// Whether the tags of `texts` are the distinct `languages`, spelled the same.
pub(crate) fn holds_exactly<T>(texts: &BTreeMap<String, T>, languages: &[String]) -> bool {
    texts.len() == languages.len()
        && languages
            .iter()
            .all(|language| texts.contains_key(language))
}
