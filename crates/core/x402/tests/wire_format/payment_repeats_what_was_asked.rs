// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Payment repeats what was asked": the message of a payment as another reader sees it, once its
//! header is decoded, the ways to pay and the payloads that are refused, and the limit of the header.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use nolishido_x402::{
    PaymentSignature, X402Error, parse_payment_required, write_payment_signature,
};
use serde_json::value::RawValue;

use crate::challenge_text::{
    RESOURCE, challenge_of, challenge_with, entry, entry_with, header_of, with_another,
};

/// The members of the message that `payment` carries, each with its characters; none when the message is no JSON
/// object.
fn members_of(payment: &PaymentSignature) -> Option<BTreeMap<String, String>> {
    let message = STANDARD.decode(payment.as_str()).ok()?;
    let members: BTreeMap<String, Box<RawValue>> = serde_json::from_slice(&message).ok()?;
    Some(
        members
            .into_iter()
            .map(|(name, value)| (name, value.get().to_owned()))
            .collect(),
    )
}

/// A payload that gives a message of `bytes` bytes, for the good challenge and its entry.
fn payload_for_message_of(bytes: usize) -> String {
    let frame = r#"{"x402Version":2,"resource":,"accepted":,"payload":{"signature":""}}"#;
    let missing = bytes - frame.len() - RESOURCE.len() - entry().len();
    format!(r#"{{"signature":"{}"}}"#, "a".repeat(missing))
}

#[test]
fn message_of_a_signed_payment() {
    let resource = r#"{"url": "https://api.example.org/v1/books","shelf":{"row": 7}}"#;
    let extra = r#"{"rate": 1.10,"serial":123456789012345678901234567890}"#;
    let accepted = with_another(&entry_with("extra", extra), "desk", r#"{"row": 7}"#);
    let other = r#"{"scheme":"other","network":"example:2","amount":"20000","asset":"asset-two","payTo":"library-two","maxTimeoutSeconds":90,"extra":{"rate": 2.20}}"#;
    let extensions = r#"{"catalogue": {"info":{"note":"one"},"schema":{},"edition": 1.10}}"#;
    let payload = r#"{"signature": "signed-by-another","rate": 1.10}"#;
    let header = header_of(format!(
        r#"{{"x402Version":2,"resource":{resource},"accepts":[{other},{accepted}],"extensions":{extensions}}}"#
    ));
    let required = parse_payment_required(&header).expect("the challenge is good");

    let payment = write_payment_signature(&required, &required.accepts()[1], payload);

    let members = [
        ("x402Version", "2"),
        ("resource", resource),
        ("accepted", accepted.as_str()),
        ("payload", payload),
        ("extensions", extensions),
    ]
    .map(|(name, value)| (name.to_owned(), value.to_owned()));
    assert_eq!(
        payment.map(|payment| members_of(&payment)),
        Ok(Some(BTreeMap::from(members)))
    );
    assert_eq!(PaymentSignature::HEADER, "payment-signature");
}

#[test]
fn way_to_pay_of_another_challenge() {
    let other_resource = r#"{"url":"https://api.example.org/v1/maps"}"#;
    let first = parse_payment_required(&header_of(challenge_of(&[entry()])))
        .expect("the challenge is good");
    let second = parse_payment_required(&header_of(challenge_with("resource", other_resource)))
        .expect("the challenge is good");

    let payment = write_payment_signature(&first, &second.accepts()[0], "{}");

    assert_eq!(payment.err(), Some(X402Error::NotOffered));
}

#[test]
fn challenge_with_no_extensions() {
    let challenges = [
        ("no extensions", challenge_of(&[entry()])),
        ("extensions null", challenge_with("extensions", "null")),
    ];

    let with_extensions = challenges.map(|(case, challenge)| {
        let required =
            parse_payment_required(&header_of(challenge)).expect("the challenge is good");
        let payment = write_payment_signature(&required, &required.accepts()[0], "{}");
        let members = payment.map(|payment| members_of(&payment));
        (
            case,
            members.map(|members| members.map(|members| members.contains_key("extensions"))),
        )
    });

    assert_eq!(
        with_extensions,
        [
            ("no extensions", Ok(Some(false))),
            ("extensions null", Ok(Some(false))),
        ]
    );
}

#[test]
fn payload_that_is_no_object() {
    let payloads = [
        "[]",
        r#""signed""#,
        "{} {}",
        r#"{},"accepted":{}"#,
        r#"{"a":1,"a":2}"#,
    ];
    let required = parse_payment_required(&header_of(challenge_of(&[entry()])))
        .expect("the challenge is good");

    let refusals = payloads.map(|payload| {
        let payment = write_payment_signature(&required, &required.accepts()[0], payload);
        (payload, payment.err())
    });

    assert_eq!(
        refusals,
        payloads.map(|payload| (payload, Some(X402Error::NotPlainJson)))
    );
}

#[test]
fn message_at_its_limit() {
    // Three bytes give four characters: 6,141 bytes are the most for 8,188, and 6,142 the least for 8,192.
    let payloads = [payload_for_message_of(6_141), payload_for_message_of(6_142)];
    let required = parse_payment_required(&header_of(challenge_of(&[entry()])))
        .expect("the challenge is good");

    let lengths = payloads.map(|payload| {
        write_payment_signature(&required, &required.accepts()[0], &payload)
            .map(|payment| payment.as_str().len())
    });

    assert_eq!(lengths, [Ok(8_188), Err(X402Error::TooLong)]);
}
