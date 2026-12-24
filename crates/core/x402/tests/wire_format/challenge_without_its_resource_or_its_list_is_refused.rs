// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Challenge without its resource or its list is refused": the version, the resource, its address
//! and the list of ways to pay. Each text is a good challenge but for what its case names.

use nolishido_x402::{X402Error, parse_payment_required};

use crate::challenge_text::{challenge_with, challenge_without, entry, header_of};

/// A good challenge whose resource has the address `url`.
fn challenge_for(url: &str) -> String {
    challenge_with("resource", &format!(r#"{{"url":"{url}"}}"#))
}

#[test]
fn challenge_without_what_it_must_have() {
    let challenges = [
        ("no version", challenge_without("x402Version")),
        ("version null", challenge_with("x402Version", "null")),
        ("no resource", challenge_without("resource")),
        (
            "resource that is a text",
            challenge_with("resource", r#""https://api.example.org/v1/books""#),
        ),
        ("no url", challenge_with("resource", "{}")),
        (
            "url that is a number",
            challenge_with("resource", r#"{"url":7}"#),
        ),
        ("no accepts", challenge_without("accepts")),
        ("accepts null", challenge_with("accepts", "null")),
        (
            "accepts that is an object",
            challenge_with("accepts", &entry()),
        ),
        (
            "url with a space",
            challenge_for("https://api.example.org/v1/my books"),
        ),
        (
            "url with U+202E",
            challenge_for("https://api.example.org/v1/\u{202E}books"),
        ),
        (
            "url with an é",
            challenge_for("https://api.example.org/v1/café"),
        ),
    ];

    let refusals = challenges
        .map(|(case, challenge)| (case, parse_payment_required(&header_of(challenge)).err()));

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::MemberRefused)))
    );
}
