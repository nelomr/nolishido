// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::is_hidden_character;

/// `notes` as they are shown: an invisible character and a white space that is not U+0020 become
/// their code, such as `\u{202e}`. A line feed and a tab stay, and a carriage return before a line
/// feed is left out.
pub(crate) fn shown_notes(notes: &str) -> String {
    let mut shown = String::with_capacity(notes.len());
    for character in notes.replace("\r\n", "\n").chars() {
        if matches!(character, ' ' | '\n' | '\t')
            || !(is_hidden_character(character) || character.is_whitespace())
        {
            shown.push(character);
        } else {
            shown.extend(character.escape_unicode());
        }
    }
    shown
}
