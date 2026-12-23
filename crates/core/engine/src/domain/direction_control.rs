// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Whether `text` holds a character that may turn its direction.
pub(super) fn holds_direction_control(text: &str) -> bool {
    text.contains(is_direction_control)
}

/// Whether `character` has the property `Bidi_Control` of Unicode 17.0.
fn is_direction_control(character: char) -> bool {
    matches!(
        character,
        '\u{61C}' | '\u{200E}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}
