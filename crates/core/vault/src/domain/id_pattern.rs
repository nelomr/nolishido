// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The longest short id, in bytes: one leading letter plus at most 31 more.
const SHORT_ID_MAX_LEN: usize = 32;

/// Whether `text` matches `^[a-z][a-z0-9-]{0,31}$`: the pattern of trust domain ids, file ids and
/// names of signing keys.
pub(super) fn is_short_id(text: &str) -> bool {
    text.len() <= SHORT_ID_MAX_LEN && is_segment(text)
}

/// Whether `text` matches `^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$`: two or more segments joined by
/// dots, the bundle id pattern.
pub(super) fn is_dotted_id(text: &str) -> bool {
    text.contains('.') && text.split('.').all(is_segment)
}

/// Whether `text` matches `^[a-z][a-z0-9-]*$`: a lowercase ASCII letter, then lowercase ASCII
/// letters, digits or hyphens.
fn is_segment(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}
