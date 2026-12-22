// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::ops::RangeInclusive;

use nolishido_pack::is_hidden_character;

/// Characters that show nothing and that `is_hidden_character` leaves out: the rest of the property
/// `Default_Ignorable_Code_Point` of Unicode 17.0, and the blanks that are no white space (U+2800, U+13441,
/// U+13442 and U+1D159).
const OTHER_INVISIBLE_RANGES: [RangeInclusive<char>; 13] = [
    '\u{34F}'..='\u{34F}',
    '\u{115F}'..='\u{1160}',
    '\u{17B4}'..='\u{17B5}',
    '\u{180B}'..='\u{180F}',
    '\u{2065}'..='\u{2065}',
    '\u{2800}'..='\u{2800}',
    '\u{3164}'..='\u{3164}',
    '\u{FE00}'..='\u{FE0F}',
    '\u{FFA0}'..='\u{FFA0}',
    '\u{FFF0}'..='\u{FFF8}',
    '\u{13441}'..='\u{13442}',
    '\u{1D159}'..='\u{1D159}',
    '\u{E0000}'..='\u{E0FFF}',
];

/// A copy of `text` without its control characters and others that show nothing, or nothing when it holds
/// none. White space stays, or two words would become one.
pub(super) fn clean_copy(text: &str) -> Option<String> {
    text.contains(is_removed)
        .then(|| text.replace(is_removed, ""))
}

fn is_removed(character: char) -> bool {
    !character.is_whitespace() && shows_nothing(character)
}

fn shows_nothing(character: char) -> bool {
    is_hidden_character(character)
        || OTHER_INVISIBLE_RANGES
            .iter()
            .any(|range| range.contains(&character))
}
