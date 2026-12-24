// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The characters that a value of a message may have, and how many.

/// The most characters of a name: a scheme, an asset, a receiver, a method, a flow, a transaction or the code of a
/// failure.
const LONGEST_NAME: usize = 256;

/// Whether `text` has 1 to [`LONGEST_NAME`] visible ASCII characters.
pub(crate) fn is_visible_name(text: &str) -> bool {
    (1..=LONGEST_NAME).contains(&text.len()) && is_visible(text)
}

/// Whether every character of `text` is visible ASCII, from `!` to `~`: no space, no character that is
/// hidden or turns the direction of the text, and none of another script that looks like one of these.
pub(crate) fn is_visible(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_graphic())
}
