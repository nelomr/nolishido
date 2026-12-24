// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Debug text and errors say nothing of who pays": a word that is in every private value, looked for
//! in the debug text of each type and in what each error tells; and what a debug text does tell.

use std::error::Error;

use nolishido_x402::{
    X402Error, parse_payment_required, parse_settlement_response, write_payment_signature,
};

use crate::challenge_text::{challenge_of, challenge_with, entry, entry_with, header_of};

/// What `error` and each of its sources say, as text and as debug text.
fn told_by(error: X402Error) -> String {
    let mut told = Vec::new();
    let mut next: Option<&dyn Error> = Some(&error);
    while let Some(error) = next {
        told.push(format!("{error} {error:?}"));
        next = error.source();
    }
    told.join(" ")
}

#[test]
fn debug_text_of_each() {
    let entry = entry_with(
        "extra",
        r#"{"assetTransferMethod":"lighthouse","paymentFlow":"lighthouse"}"#,
    )
    .replace("library-one", "lighthouse")
    .replace("10000", "73.19");
    let challenge = challenge_of(&[entry.clone(), entry]).replace("/books", "/lighthouse");
    let required = parse_payment_required(&header_of(challenge)).expect("the challenge is good");
    let accepted = &required.accepts()[0];
    let settlement = parse_settlement_response(&header_of(
        r#"{"success":true,"transaction":"lighthouse","network":"example:1"}"#,
    ))
    .expect("the settlement is good");
    let payment = write_payment_signature(&required, accepted, r#"{"signature":"lighthouse"}"#)
        .expect("the payload is good");

    // No other part of the text of the challenge has a digit.
    let told = [
        (
            "challenge",
            format!("{required:?}"),
            vec!["PaymentRequired", "2"],
        ),
        (
            "way to pay",
            format!("{accepted:?}"),
            vec!["PaymentRequirements", "exact", "example:1", "73.19"],
        ),
        (
            "amount",
            format!("{:?}", accepted.amount()),
            vec!["Amount", "73.19"],
        ),
        (
            "settlement",
            format!("{settlement:?}"),
            vec!["SettlementResponse", "true"],
        ),
        ("payment", format!("{payment:?}"), vec!["PaymentSignature"]),
    ]
    .map(|(what, text, mut missing)| {
        missing.retain(|value| !text.contains(value));
        let holds = text.contains("lighthouse") || text.contains(payment.as_str());
        (what, missing, holds)
    });

    assert_eq!(
        told,
        ["challenge", "way to pay", "amount", "settlement", "payment"].map(|what| (
            what,
            vec![],
            false
        ))
    );
}

#[test]
fn text_of_an_error() {
    let required = parse_payment_required(&header_of(challenge_of(&[entry()])))
        .expect("the challenge is good");
    let refused_challenge = challenge_with(
        "resource",
        r#"{"url":"https://api.example.org/v1/the lighthouse"}"#,
    );
    let refused_payload = r#"{"lighthouse":1,"lighthouse":2}"#;
    let refused_settlement =
        r#"{"success":true,"transaction":"the lighthouse","network":"example:1"}"#;
    let errors = [
        (
            "challenge",
            parse_payment_required(&header_of(refused_challenge)).err(),
        ),
        (
            "payload",
            write_payment_signature(&required, &required.accepts()[0], refused_payload).err(),
        ),
        (
            "settlement",
            parse_settlement_response(&header_of(refused_settlement)).err(),
        ),
    ];

    let told = errors.map(|(what, error)| {
        let holds = error.is_some_and(|error| told_by(error).contains("lighthouse"));
        (what, error, holds)
    });

    assert_eq!(
        told,
        [
            ("challenge", Some(X402Error::MemberRefused), false),
            ("payload", Some(X402Error::NotPlainJson), false),
            ("settlement", Some(X402Error::MemberRefused), false),
        ]
    );
}
