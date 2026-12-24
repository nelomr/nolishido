// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rule of the id of a network (CAIP-2): `namespace:reference`.

use std::ops::RangeInclusive;

/// How many characters a namespace has.
const NAMESPACE_LENGTH: RangeInclusive<usize> = 3..=8;

/// How many characters a reference has.
const REFERENCE_LENGTH: RangeInclusive<usize> = 1..=32;

/// Whether `text` is a CAIP-2 id.
pub(crate) fn is_network_id(text: &str) -> bool {
    text.split_once(':')
        .is_some_and(|(namespace, reference)| is_namespace(namespace) && is_reference(reference))
}

/// Whether `text` has 3 to 8 lowercase letters, digits and hyphens.
fn is_namespace(text: &str) -> bool {
    NAMESPACE_LENGTH.contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// Whether `text` has 1 to 32 letters, digits, hyphens and underscores.
fn is_reference(text: &str) -> bool {
    REFERENCE_LENGTH.contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}
