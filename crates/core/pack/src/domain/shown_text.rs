// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts of a manifest that people read: the name of the pack and its legal text.

use super::catalog::{Joiners, is_hidden, is_safe_text};

/// The most characters of the name of a pack.
const LONGEST_PACK_NAME: usize = 100;

/// The most characters of a legal text.
const LONGEST_LEGAL_TEXT: usize = 20_000;

/// The four Hangul fillers and the full and half blanks of the Egyptian hieroglyphs: letters for Unicode
/// that show nothing.
const BLANK_LETTERS: [char; 6] = [
    '\u{115F}',
    '\u{1160}',
    '\u{3164}',
    '\u{FFA0}',
    '\u{13441}',
    '\u{13442}',
];

/// Whether `name` is a safe text of the catalog format, of [`LONGEST_PACK_NAME`] characters at most, that
/// shows a letter or a digit.
pub(crate) fn is_pack_name(name: &str) -> bool {
    name.chars().count() <= LONGEST_PACK_NAME
        && is_safe_text(name, Joiners::Allowed)
        && shows_a_letter_or_digit(name)
}

/// Whether `text` has [`LONGEST_LEGAL_TEXT`] characters at most, shows a letter or a digit, and holds no
/// brace and no hidden character but line feeds and the two joiners (U+200C and U+200D).
pub(crate) fn is_legal_text(text: &str) -> bool {
    text.chars().count() <= LONGEST_LEGAL_TEXT
        && shows_a_letter_or_digit(text)
        && text.chars().all(is_legal_character)
}

/// Whether `character` may be in a legal text.
fn is_legal_character(character: char) -> bool {
    match character {
        '\n' | '\u{200C}' | '\u{200D}' => true,
        '{' | '}' => false,
        _ => !is_hidden(character),
    }
}

/// Whether some character of `text` is a letter or a digit that is not one of [`BLANK_LETTERS`].
fn shows_a_letter_or_digit(text: &str) -> bool {
    text.chars()
        .any(|character| character.is_alphanumeric() && !BLANK_LETTERS.contains(&character))
}
