// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_pack::is_hidden_character;

/// A copy of `text` without its invisible characters, or nothing when it holds none. White space stays, or
/// two words would become one.
pub(super) fn clean_copy(text: &str) -> Option<String> {
    text.contains(is_removed)
        .then(|| text.replace(is_removed, ""))
}

fn is_removed(character: char) -> bool {
    !character.is_whitespace() && is_hidden_character(character)
}
