// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Only one plain message is read": the limits of the header, its base64, and the one JSON object of
//! version 2 with no repeated name. Each text is a good challenge, or a good settlement where its case says so, but
//! for what its case names.

use nolishido_x402::{X402Error, parse_payment_required, parse_settlement_response};

use crate::challenge_text::{
    RESOURCE, challenge_of, challenge_with, entry, entry_with, header_of, list, with_another,
};

/// A good challenge whose header has `characters` characters, a multiple of four, by the length of an extension.
fn header_of_length(characters: usize) -> String {
    let with_note = |note: &str| {
        challenge_with(
            "extensions",
            &format!(r#"{{"catalogue":{{"note":"{note}"}}}}"#),
        )
    };
    let missing = characters / 4 * 3 - with_note("").len();
    header_of(with_note(&"a".repeat(missing)))
}

/// The header of a good settlement, with `characters` characters, a multiple of four, by the length of its payer.
fn settlement_of_length(characters: usize) -> String {
    let paid_by = |payer: &str| {
        format!(
            r#"{{"success":true,"transaction":"hash-one","network":"example:1","payer":"{payer}"}}"#
        )
    };
    let missing = characters / 4 * 3 - paid_by("").len();
    header_of(paid_by(&"a".repeat(missing)))
}

/// A good challenge of `levels` levels, by lists in an extension. The message is the first level, and its
/// extensions the second.
fn challenge_of_levels(levels: usize) -> String {
    let (open, close) = ("[".repeat(levels - 2), "]".repeat(levels - 2));
    challenge_with("extensions", &format!(r#"{{"catalogue":{open}{close}}}"#))
}

/// A good challenge whose resource has the JSON text `description` as its description.
fn challenge_described(description: &str) -> String {
    challenge_with(
        "resource",
        &with_another(RESOURCE, "description", description),
    )
}

#[test]
fn header_at_its_limit() {
    let challenges = [header_of_length(16_384), header_of_length(16_388)];
    let settlements = [settlement_of_length(16_384), settlement_of_length(16_388)];

    let challenges = challenges.map(|header| (header.len(), parse_payment_required(&header).err()));
    let settlements =
        settlements.map(|header| (header.len(), parse_settlement_response(&header).err()));

    let expected = [(16_384, None), (16_388, Some(X402Error::TooLong))];
    assert_eq!(
        [("challenge", challenges), ("settlement", settlements)],
        [("challenge", expected), ("settlement", expected)]
    );

    let depths = [127, 128].map(|levels| {
        let header = header_of(challenge_of_levels(levels));
        (levels, parse_payment_required(&header).err())
    });
    assert_eq!(depths, [(127, None), (128, Some(X402Error::NotPlainJson))]);
}

#[test]
fn base64_written_in_another_way() {
    // Three equal characters in a row, wherever they begin, give a `/` for `?` and a `+` for `>`. The length of
    // the text leaves one byte for the last four characters, which are then `fQ==`.
    let header = header_of(challenge_described(r#""???>>>""#));
    let unpadded = header.strip_suffix("==").expect("the header is padded");
    let before_last = unpadded
        .strip_suffix('Q')
        .expect("the text ends with a brace");
    let (start, rest) = header.split_at(8);
    let headers = [
        ("without padding", unpadded.to_owned()),
        ("a space inside", format!("{start} {rest}")),
        ("- and _", header.replace('+', "-").replace('/', "_")),
        ("bits left over", format!("{before_last}R==")),
    ];

    let refusals = headers.map(|(case, header)| (case, parse_payment_required(&header).err()));

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::NotBase64)))
    );
}

#[test]
fn text_that_is_not_one_json_object() {
    let good = challenge_of(&[entry()]);
    let described = challenge_described(r#""~""#);
    let (before, after) = described.split_once('~').expect("the description is there");
    let lists = format!(r#"{{"lists":{}{}}}"#, "[".repeat(200), "]".repeat(200));
    let headers = [
        (
            "a list of the members",
            header_of(format!("[2,{RESOURCE},{}]", list(&[entry()]))),
        ),
        ("null", header_of("null")),
        ("followed by {}", header_of(format!("{good}{{}}"))),
        (
            "a byte that is no UTF-8",
            header_of([before.as_bytes(), b"\xFF", after.as_bytes()].concat()),
        ),
        (
            "half of a character",
            header_of(challenge_described(r#""\ud800""#)),
        ),
        (
            "200 lists inside each other",
            header_of(challenge_of(&[entry_with("extra", &lists)])),
        ),
        (
            "1e999",
            header_of(challenge_of(&[entry_with("extra", r#"{"most":1e999}"#)])),
        ),
    ];

    let refusals = headers.map(|(case, header)| (case, parse_payment_required(&header).err()));

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::NotPlainJson)))
    );
}

#[test]
fn name_that_is_repeated() {
    let accepts = list(&[entry()]);
    let pay_to_twice = with_another(&entry(), "payTo", r#""library-two""#);
    let pay_to_escaped = entry_with(r"pay\u0054o", r#""library-two""#);
    let extra = r#"{"feePayer":"payer-one","feePayer":"payer-two"}"#;
    let extensions = r#"{"catalogue":{"note":"one","note":"two"}}"#;
    let settlement = r#"{"success":true,"transaction":"hash-one","transaction":"hash-two","network":"example:1"}"#;
    let refusal = |challenge: String| parse_payment_required(&header_of(challenge)).err();

    let refusals = [
        (
            "accepts",
            refusal(with_another(&challenge_of(&[entry()]), "accepts", &accepts)),
        ),
        ("payTo", refusal(challenge_of(&[pay_to_twice]))),
        (
            r"payTo and pay\u0054o",
            refusal(challenge_of(&[pay_to_escaped])),
        ),
        (
            "a member of extra",
            refusal(challenge_of(&[entry_with("extra", extra)])),
        ),
        (
            "a member inside an extension",
            refusal(challenge_with("extensions", extensions)),
        ),
        (
            "transaction of a settlement",
            parse_settlement_response(&header_of(settlement)).err(),
        ),
    ];

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::NotPlainJson)))
    );
}

#[test]
fn another_version() {
    let version_1 = r#"{"x402Version":1,"error":"payment needed","accepts":[{"scheme":"exact","network":"example","maxAmountRequired":"10000","resource":"https://api.example.org/v1/books","description":"Books","mimeType":"application/json","payTo":"library-one","maxTimeoutSeconds":60,"asset":"asset-one"}]}"#;
    let challenges = [
        ("1, in its own form", version_1.to_owned()),
        ("3", challenge_with("x402Version", "3")),
        (r#""2""#, challenge_with("x402Version", r#""2""#)),
        ("2.0", challenge_with("x402Version", "2.0")),
    ];

    let refusals = challenges
        .map(|(case, challenge)| (case, parse_payment_required(&header_of(challenge)).err()));

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::OtherVersion)))
    );
}
