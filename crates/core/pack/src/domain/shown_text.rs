// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts of a manifest that people read: the name of the pack and its legal text.

use super::catalog::{has_letter_or_digit, is_plain_character, is_safe_text};

/// The most characters of the name of a pack.
const LONGEST_PACK_NAME: usize = 100;

/// The most characters of a legal text.
const LONGEST_LEGAL_TEXT: usize = 20_000;

/// Whether `name` is a safe text of the catalog format, of [`LONGEST_PACK_NAME`] characters at most, that
/// has a letter or a digit.
pub(crate) fn is_pack_name(name: &str) -> bool {
    name.chars().count() <= LONGEST_PACK_NAME && is_safe_text(name) && has_letter_or_digit(name)
}

/// Whether `text` has [`LONGEST_LEGAL_TEXT`] characters at most, has a letter or a digit, and holds no
/// brace, no invisible character and no white space but U+0020 and line feeds.
pub(crate) fn is_legal_text(text: &str) -> bool {
    text.chars().count() <= LONGEST_LEGAL_TEXT
        && has_letter_or_digit(text)
        && text.chars().all(is_legal_character)
}

/// Whether `character` may be in a legal text.
fn is_legal_character(character: char) -> bool {
    match character {
        '\n' => true,
        '{' | '}' => false,
        _ => is_plain_character(character),
    }
}
