// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What a settlement says is not judged": the values that a settlement gives, the reasons that are
//! no code, and the settlements that are refused.

use nolishido_x402::{SettlementResponse, X402Error, parse_settlement_response};

use crate::challenge_text::header_of;

/// The values of a settlement.
#[derive(Debug, PartialEq, Eq)]
struct ReadSettlement {
    success: bool,
    transaction: Option<String>,
    network: String,
    error_reason: Option<String>,
}

impl From<SettlementResponse> for ReadSettlement {
    fn from(settlement: SettlementResponse) -> Self {
        Self {
            success: settlement.success(),
            transaction: settlement.transaction().map(str::to_owned),
            network: settlement.network().to_owned(),
            error_reason: settlement.error_reason().map(str::to_owned),
        }
    }
}

/// The values of the settlement whose JSON text is `text`.
fn read(text: &str) -> Result<ReadSettlement, X402Error> {
    parse_settlement_response(&header_of(text)).map(ReadSettlement::from)
}

#[test]
fn payment_that_was_settled() {
    let longest = "a".repeat(256);

    let settlements = ["hash-one", longest.as_str()].map(|transaction| {
        read(&format!(
            r#"{{"success":true,"transaction":"{transaction}","network":"example:1","payer":"payer-one"}}"#
        ))
    });

    assert_eq!(
        settlements,
        ["hash-one", longest.as_str()].map(|transaction| Ok(ReadSettlement {
            success: true,
            transaction: Some(transaction.to_owned()),
            network: "example:1".to_owned(),
            error_reason: None,
        }))
    );
    let with_reason = read(
        r#"{"success":true,"errorReason":"some_code","transaction":"hash-one","network":"example:1"}"#,
    );
    assert_eq!(
        with_reason,
        Ok(ReadSettlement {
            success: true,
            transaction: Some("hash-one".to_owned()),
            network: "example:1".to_owned(),
            error_reason: Some("some_code".to_owned()),
        })
    );
    assert_eq!(SettlementResponse::HEADER, "payment-response");
}

#[test]
fn settlement_that_may_still_end() {
    let settlement = read(
        r#"{"success":false,"errorReason":"settlement_pending","transaction":"hash-one","network":"example:1"}"#,
    );

    assert_eq!(
        settlement,
        Ok(ReadSettlement {
            success: false,
            transaction: Some("hash-one".to_owned()),
            network: "example:1".to_owned(),
            error_reason: Some("settlement_pending".to_owned()),
        })
    );
}

#[test]
fn reason_that_is_no_code() {
    let too_long = format!(r#""{}""#, "a".repeat(257));
    let reasons = [
        ("words", r#""Balance too low""#),
        ("257 letters", too_long.as_str()),
        ("null", "null"),
        ("a number", "7"),
    ];

    let settlements = reasons.map(|(case, reason)| {
        let settlement = read(&format!(
            r#"{{"success":false,"errorReason":{reason},"transaction":"","network":"example:1"}}"#
        ));
        (
            case,
            settlement.map(|settlement| (settlement.error_reason, settlement.transaction)),
        )
    });

    assert_eq!(
        settlements,
        reasons.map(|(case, _)| (case, Ok((None, None))))
    );
}

#[test]
fn settlement_that_breaks_a_rule() {
    let too_long = format!(
        r#"{{"success":true,"transaction":"{}","network":"example:1"}}"#,
        "a".repeat(257)
    );
    let settlements = [
        (
            "success that is a text",
            r#"{"success":"true","transaction":"hash-one","network":"example:1"}"#,
        ),
        (
            "no success",
            r#"{"transaction":"hash-one","network":"example:1"}"#,
        ),
        (
            "network base",
            r#"{"success":true,"transaction":"hash-one","network":"base"}"#,
        ),
        (
            "no transaction",
            r#"{"success":true,"network":"example:1"}"#,
        ),
        (
            "transaction with a space",
            r#"{"success":true,"transaction":"hash one","network":"example:1"}"#,
        ),
        ("transaction of 257", too_long.as_str()),
    ];

    let refusals = settlements.map(|(case, settlement)| (case, read(settlement).err()));

    assert_eq!(
        refusals,
        refusals.map(|(case, _)| (case, Some(X402Error::MemberRefused)))
    );
}
