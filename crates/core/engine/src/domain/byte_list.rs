// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The counts of bytes of a private key: its seed alone, or the seed and the public key.
const KEY_BYTES: [usize; 2] = [32, 64];

/// Whether `text` holds a list of exactly as many bytes as a private key, as tools print one. The list opens
/// with a square bracket, a brace or a parenthesis, and goes up to the next bracket of any kind or, when it
/// is cut, to the end of the text.
///
/// It is linear in the length of `text`: the parts between brackets do not overlap.
pub(super) fn holds_key_bytes(text: &str) -> bool {
    text.split(['[', '{', '('])
        .skip(1)
        .filter_map(|opened| opened.split([']', '}', ')']).next())
        .any(is_key_bytes)
}

/// Whether the items of `list`, between commas or white space, are the bytes of a key. What stands before
/// the last colon of an item is taken as its index, and is not read.
fn is_key_bytes(list: &str) -> bool {
    let mut numbers = list
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter_map(|item| item.rsplit(':').next())
        .filter(|number| !number.is_empty());
    KEY_BYTES.contains(&numbers.clone().count()) && numbers.all(is_byte)
}

/// Whether `number` is a byte, signed or not.
fn is_byte(number: &str) -> bool {
    number.parse::<u8>().is_ok() || number.parse::<i8>().is_ok()
}
