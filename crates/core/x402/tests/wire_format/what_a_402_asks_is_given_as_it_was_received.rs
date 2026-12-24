// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What a 402 asks is given as it was received": the address and each way to pay, in the order
//! received, and nothing of the members that are not given.

use nolishido_x402::PaymentRequired;

use crate::challenge_text::{RESOURCE, challenge_of, challenge_with, header_of, with_another};
use crate::read_challenge::{ReadChallenge, ReadEntry, read, read_each};

#[test]
fn challenge_with_two_ways_to_pay() {
    let header = header_of(
        r#"{"x402Version":2,"resource":{"url":"https://api.example.org/v1/books?title=sea"},"accepts":[
        {"scheme":"exact","network":"example:1","amount":"10000","asset":"asset-one","payTo":"library-one","maxTimeoutSeconds":60,
        "extra":{"feePayer": "payer-one", "paymentFlow":"upfront","assetTransferMethod":"sequence"}},
        {"scheme":"exact","network":"example:2","amount":"10.5","asset":"asset-two","payTo":"library-two","maxTimeoutSeconds":90,
        "extra":null}]}"#,
    );

    let challenge = read(&header);

    let first = ReadEntry {
        scheme: "exact".to_owned(),
        network: "example:1".to_owned(),
        amount: "10000".to_owned(),
        asset: "asset-one".to_owned(),
        pay_to: "library-one".to_owned(),
        max_timeout_seconds: 60,
        asset_transfer_method: Some("sequence".to_owned()),
        payment_flow: Some("upfront".to_owned()),
        extra: Some(
            r#"{"feePayer": "payer-one", "paymentFlow":"upfront","assetTransferMethod":"sequence"}"#
                .to_owned(),
        ),
    };
    let second = ReadEntry {
        scheme: "exact".to_owned(),
        network: "example:2".to_owned(),
        amount: "10.5".to_owned(),
        asset: "asset-two".to_owned(),
        pay_to: "library-two".to_owned(),
        max_timeout_seconds: 90,
        asset_transfer_method: None,
        payment_flow: None,
        extra: None,
    };
    assert_eq!(
        challenge,
        Ok(ReadChallenge {
            resource_url: "https://api.example.org/v1/books?title=sea".to_owned(),
            accepts: vec![first, second],
        })
    );
    assert_eq!(PaymentRequired::HEADER, "payment-required");
}

#[test]
fn members_that_are_not_given() {
    let turned = "\"Books\u{202E}\"";
    let resource = ["description", "serviceName", "iconUrl"]
        .iter()
        .fold(RESOURCE.to_owned(), |resource, member| {
            with_another(&resource, member, turned)
        });
    let challenge = with_another(&challenge_with("resource", &resource), "error", "7");
    let header = header_of(with_another(&challenge, "shelf", r#"{"row":7}"#));

    let challenge = read(&header);

    assert_eq!(
        challenge,
        Ok(ReadChallenge {
            resource_url: "https://api.example.org/v1/books".to_owned(),
            accepts: vec![ReadEntry {
                scheme: "exact".to_owned(),
                network: "example:1".to_owned(),
                amount: "10000".to_owned(),
                asset: "asset-one".to_owned(),
                pay_to: "library-one".to_owned(),
                max_timeout_seconds: 60,
                asset_transfer_method: None,
                payment_flow: None,
                extra: None,
            }],
        })
    );
}

#[test]
fn challenge_with_no_way_to_pay() {
    let header = header_of(challenge_of(&[]));

    let networks = read_each(&header, |entry| entry.network().to_owned());

    assert_eq!(networks, Ok(vec![]));
}
