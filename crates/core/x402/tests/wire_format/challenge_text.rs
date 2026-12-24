// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON text of a good challenge, with the member that a scenario changes, and the header that carries it.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// The resource of the good challenge.
pub const RESOURCE: &str = r#"{"url":"https://api.example.org/v1/books"}"#;

/// The members of the good entry, each with its JSON text.
const ENTRY: [(&str, &str); 6] = [
    ("scheme", r#""exact""#),
    ("network", r#""example:1""#),
    ("amount", r#""10000""#),
    ("asset", r#""asset-one""#),
    ("payTo", r#""library-one""#),
    ("maxTimeoutSeconds", "60"),
];

/// The header that carries `text`.
pub fn header_of(text: impl AsRef<[u8]>) -> String {
    STANDARD.encode(text)
}

/// The good entry.
pub fn entry() -> String {
    object(ENTRY)
}

/// The good entry, whose `member` is the JSON text `value`, given last.
pub fn entry_with(member: &str, value: &str) -> String {
    object(others(&ENTRY, member).chain([(member, value)]))
}

/// The good entry without `member`.
pub fn entry_without(member: &str) -> String {
    object(others(&ENTRY, member))
}

/// The good challenge, whose `member` is the JSON text `value`, given last.
pub fn challenge_with(member: &str, value: &str) -> String {
    let accepts = list(&[entry()]);
    object(others(&challenge(&accepts), member).chain([(member, value)]))
}

/// The good challenge without `member`.
pub fn challenge_without(member: &str) -> String {
    let accepts = list(&[entry()]);
    object(others(&challenge(&accepts), member))
}

/// The good challenge, whose ways to pay are `entries`.
pub fn challenge_of(entries: &[String]) -> String {
    challenge_with("accepts", &list(entries))
}

/// The JSON list of `items`.
pub fn list(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

/// The JSON object `object` with one member more, given first, even when it has that name already.
pub fn with_another(object: &str, member: &str, value: &str) -> String {
    object.replacen('{', &format!(r#"{{"{member}":{value},"#), 1)
}

/// The members of the good challenge, each with its JSON text.
fn challenge(accepts: &str) -> [(&str, &str); 3] {
    [
        ("x402Version", "2"),
        ("resource", RESOURCE),
        ("accepts", accepts),
    ]
}

/// `members` but the one named `member`.
fn others<'a>(
    members: &[(&'a str, &'a str)],
    member: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    members
        .iter()
        .copied()
        .filter(move |(name, _)| *name != member)
}

/// The JSON object of `members`.
fn object<'a>(members: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let members: Vec<String> = members
        .into_iter()
        .map(|(name, value)| format!(r#""{name}":{value}"#))
        .collect();
    format!("{{{}}}", members.join(","))
}
