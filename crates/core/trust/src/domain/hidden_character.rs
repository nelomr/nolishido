// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::ops::RangeInclusive;

/// The invisible characters of Unicode 17.0, in order, but those of the general category Cc (control),
/// which are `char::is_control`. They are:
///
/// - those of the general categories Cf (format), Zl (line separator) and Zp (paragraph separator);
/// - the others of the property `Default_Ignorable_Code_Point`;
/// - the marks whose `Indic_Syllabic_Category` is `Invisible_Stacker` or `Number_Joiner`;
/// - U+2800, U+2D7F, U+FFFC, U+13440 to U+13442, U+16FE4, U+1BC9D and U+1D159, which no property names.
const HIDDEN_CHARACTER_RANGES: [RangeInclusive<char>; 45] = [
    '\u{AD}'..='\u{AD}',
    '\u{34F}'..='\u{34F}',
    '\u{600}'..='\u{605}',
    '\u{61C}'..='\u{61C}',
    '\u{6DD}'..='\u{6DD}',
    '\u{70F}'..='\u{70F}',
    '\u{890}'..='\u{891}',
    '\u{8E2}'..='\u{8E2}',
    '\u{1039}'..='\u{1039}',
    '\u{115F}'..='\u{1160}',
    '\u{17B4}'..='\u{17B5}',
    '\u{17D2}'..='\u{17D2}',
    '\u{180B}'..='\u{180F}',
    '\u{1A60}'..='\u{1A60}',
    '\u{1BAB}'..='\u{1BAB}',
    '\u{200B}'..='\u{200F}',
    '\u{2028}'..='\u{202E}',
    '\u{2060}'..='\u{206F}',
    '\u{2800}'..='\u{2800}',
    '\u{2D7F}'..='\u{2D7F}',
    '\u{3164}'..='\u{3164}',
    '\u{AAF6}'..='\u{AAF6}',
    '\u{FE00}'..='\u{FE0F}',
    '\u{FEFF}'..='\u{FEFF}',
    '\u{FFA0}'..='\u{FFA0}',
    '\u{FFF0}'..='\u{FFFC}',
    '\u{10A3F}'..='\u{10A3F}',
    '\u{1107F}'..='\u{1107F}',
    '\u{110BD}'..='\u{110BD}',
    '\u{110CD}'..='\u{110CD}',
    '\u{11133}'..='\u{11133}',
    '\u{113D0}'..='\u{113D0}',
    '\u{1193E}'..='\u{1193E}',
    '\u{11A47}'..='\u{11A47}',
    '\u{11A99}'..='\u{11A99}',
    '\u{11D45}'..='\u{11D45}',
    '\u{11D97}'..='\u{11D97}',
    '\u{11F42}'..='\u{11F42}',
    '\u{13430}'..='\u{13442}',
    '\u{16FE4}'..='\u{16FE4}',
    '\u{1BC9D}'..='\u{1BC9D}',
    '\u{1BCA0}'..='\u{1BCA3}',
    '\u{1D159}'..='\u{1D159}',
    '\u{1D173}'..='\u{1D17A}',
    '\u{E0000}'..='\u{E0FFF}',
];

/// Whether `character` is invisible, by Unicode 17.0: a control, format, line-separator or
/// paragraph-separator character, another one of the property `Default_Ignorable_Code_Point`, a mark that
/// only stacks letters or joins digits, or one of the few others that show nothing, such as U+2800. A later
/// version may add others.
///
/// White space such as U+00A0 is not in it: without that character, two words would become one. A tab and a
/// line break are in it, as control characters.
///
/// ```
/// use nolishido_trust::is_hidden_character;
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
