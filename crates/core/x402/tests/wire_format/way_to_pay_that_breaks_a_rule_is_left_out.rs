// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Way to pay that breaks a rule is left out": the rules of the network, the names, the receiver, the
//! seconds and the data of the scheme. Each entry is good but for the member that its case changes. Where that
//! member does not tell the entries apart, the network does: it is the name of the case.

use crate::challenge_text::{challenge_of, entry_with, entry_without, header_of};
use crate::read_challenge::read_each;

/// The good entry `entry`, on the network named after `case`.
fn named(case: &str, entry: &str) -> String {
    entry.replace("example:1", &format!("example:{case}"))
}

#[test]
fn networks() {
    let longest = format!("abc:{}", "a".repeat(32));
    let too_long = format!("abc:{}", "a".repeat(33));
    let networks = [
        "example:1",
        "examples:1",
        longest.as_str(),
        "a-b1:Az_9-z",
        "base",
        "ab:1",
        "ninechars:1",
        "Example:1",
        "example:",
        "example:a.b",
        too_long.as_str(),
    ];
    let entries = networks.map(|network| entry_with("network", &format!(r#""{network}""#)));

    let given = read_each(&header_of(challenge_of(&entries)), |entry| {
        entry.network().to_owned()
    });

    assert_eq!(
        given,
        Ok(vec![
            "example:1".to_owned(),
            "examples:1".to_owned(),
            longest,
            "a-b1:Az_9-z".to_owned()
        ])
    );
}

#[test]
fn names_and_receivers() {
    let longest = "a".repeat(256);
    let too_long = "a".repeat(257);
    let paid_to = |receiver: &str| entry_with("payTo", &format!(r#""{receiver}""#));
    let entries = [
        named("receiver-of-256", &paid_to(&longest)),
        named("empty-receiver", &paid_to("")),
        named("receiver-of-257", &paid_to(&too_long)),
        named("receiver-with-a-space", &paid_to("library one")),
        named("receiver-with-001b", &paid_to(r"library\u001bone")),
        named("receiver-with-007f", &paid_to(r"library\u007fone")),
        named("receiver-with-200B", &paid_to("library\u{200B}one")),
        named("receiver-with-cyrillic", &paid_to("libr\u{430}ry-one")),
        named("asset-with-a-space", &entry_with("asset", r#""asset one""#)),
        named("empty-scheme", &entry_with("scheme", r#""""#)),
        named("no-receiver", &entry_without("payTo")),
        "7".to_owned(),
    ];

    let given = read_each(&header_of(challenge_of(&entries)), |entry| {
        (entry.network().to_owned(), entry.pay_to().to_owned())
    });

    assert_eq!(
        given,
        Ok(vec![("example:receiver-of-256".to_owned(), longest)])
    );
}

#[test]
fn seconds() {
    let entries = [
        ("least", "1"),
        ("most", "4294967295"),
        ("zero", "0"),
        ("negative", "-1"),
        ("with-a-fraction", "1.5"),
        ("over-the-most", "4294967296"),
        ("text", r#""60""#),
    ]
    .map(|(case, seconds)| named(case, &entry_with("maxTimeoutSeconds", seconds)));

    let given = read_each(&header_of(challenge_of(&entries)), |entry| {
        (entry.network().to_owned(), entry.max_timeout_seconds())
    });

    assert_eq!(
        given,
        Ok(vec![
            ("example:least".to_owned(), 1),
            ("example:most".to_owned(), 4_294_967_295),
        ])
    );
}

#[test]
fn extra_data() {
    let null_members = r#"{"paymentFlow":null,"assetTransferMethod":null}"#;
    let entries = [
        ("empty-object", "{}"),
        ("null-members", null_members),
        ("list", "[]"),
        ("text", r#""upfront""#),
        ("flow-that-is-a-number", r#"{"paymentFlow":1}"#),
        ("flow-with-a-space", r#"{"paymentFlow":"up front"}"#),
        ("empty-method", r#"{"assetTransferMethod":""}"#),
    ]
    .map(|(case, extra)| named(case, &entry_with("extra", extra)));

    let given = read_each(&header_of(challenge_of(&entries)), |entry| {
        (
            entry.network().to_owned(),
            entry.extra().map(str::to_owned),
            entry.payment_flow().map(str::to_owned),
            entry.asset_transfer_method().map(str::to_owned),
        )
    });

    assert_eq!(
        given,
        Ok([("empty-object", "{}"), ("null-members", null_members)]
            .map(|(case, extra)| (
                format!("example:{case}"),
                Some(extra.to_owned()),
                None,
                None
            ))
            .to_vec())
    );
}
