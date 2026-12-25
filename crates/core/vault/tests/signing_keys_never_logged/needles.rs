// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts that a log line must never hold for some secret bytes.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// A text to look for, with the name of the secret and the form it stands for.
struct Needle {
    label: String,
    text: String,
}

/// The name and the form of each of `secrets`, pairs of a name and its bytes, that some of `lines` has.
pub fn labels_of_the_needles_in(lines: &[String], secrets: &[(&str, Vec<u8>)]) -> Vec<String> {
    secrets
        .iter()
        .flat_map(|(name, secret)| forms_of(name, secret))
        .filter(|needle| lines.iter().any(|line| line.contains(&needle.text)))
        .map(|needle| needle.label)
        .collect()
}

/// The forms of `secret`, named after `name`: raw, hexadecimal of both cases, standard base64 without
/// its padding, and the list of decimal numbers that `{:?}` writes without its brackets, so that it is
/// also found inside a longer list. The base64 text has its own list too: it is what an item printed as
/// bytes would show.
fn forms_of(name: &str, secret: &[u8]) -> Vec<Needle> {
    let base64 = STANDARD.encode(secret).trim_end_matches('=').to_owned();
    [
        ("raw", String::from_utf8_lossy(secret).into_owned()),
        ("lowercase hexadecimal", hexadecimal(secret)),
        ("uppercase hexadecimal", hexadecimal(secret).to_uppercase()),
        ("a list of numbers", numbers(secret)),
        ("base64 as a list of numbers", numbers(base64.as_bytes())),
        ("base64", base64),
    ]
    .into_iter()
    .map(|(form, text)| Needle {
        label: format!("{name} in {form}"),
        text,
    })
    .collect()
}

/// `bytes` in lowercase hexadecimal.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect()
}

/// The list that `{:?}` writes for `bytes`, without its brackets.
fn numbers(bytes: &[u8]) -> String {
    format!("{bytes:?}").trim_matches(['[', ']']).to_owned()
}
