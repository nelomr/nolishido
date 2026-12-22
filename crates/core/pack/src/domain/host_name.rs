// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The most characters of a host name (RFC 1035).
const LONGEST_HOST_NAME: usize = 253;

/// The most characters of a label of a host name (RFC 1035).
const LONGEST_LABEL: usize = 63;

/// Whether `host` is a DNS host name in lower case (RFC 1123 section 2.1): two labels or more of letters,
/// digits and inner hyphens, the last one starting with a letter. An internationalised name is written
/// in its `xn--` form. A URL parser keeps such a text or refuses it, and never rewrites it.
pub(crate) fn is_host_name(host: &str) -> bool {
    let ends_in_a_letter_label = host
        .rsplit_once('.')
        .is_some_and(|(_, last)| last.starts_with(|first: char| first.is_ascii_lowercase()));
    host.len() <= LONGEST_HOST_NAME && ends_in_a_letter_label && host.split('.').all(is_label)
}

/// Whether `label` has 1 to [`LONGEST_LABEL`] letters, digits and hyphens, with no hyphen at either end.
fn is_label(label: &str) -> bool {
    (1..=LONGEST_LABEL).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}
