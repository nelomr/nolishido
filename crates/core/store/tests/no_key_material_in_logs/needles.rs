// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts a log record must never hold for one key: its lowercase hex, uppercase hex, standard
//! base64 and URL-safe base64. The base64 forms drop their `=` padding, so a record holding the
//! text with or without padding is found.

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE};

/// A text to look for, with the name of the key and the form it stands for.
pub struct Needle {
    pub label: String,
    pub text: String,
}

/// The four forms of `key`, named after `key_name`.
pub fn forms_of(key_name: &str, key: &[u8]) -> Vec<Needle> {
    let lowercase_hex: String = key
        .iter()
        .flat_map(|byte| {
            [
                char::from_digit(u32::from(byte >> 4), 16),
                char::from_digit(u32::from(byte & 0x0f), 16),
            ]
        })
        .flatten()
        .collect();
    let forms = [
        ("lowercase hex", lowercase_hex.clone()),
        ("uppercase hex", lowercase_hex.to_uppercase()),
        (
            "standard base64",
            STANDARD.encode(key).trim_end_matches('=').to_owned(),
        ),
        (
            "URL-safe base64",
            URL_SAFE.encode(key).trim_end_matches('=').to_owned(),
        ),
    ];
    forms
        .into_iter()
        .map(|(form, text)| Needle {
            label: format!("{key_name} as {form}"),
            text,
        })
        .collect()
}
