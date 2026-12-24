// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the JSON of what a 402 asks; the target makes its header. Each way to pay that is given must have
//! an amount and a network of the allowed characters, and the message of its payment must fit in a header and read
//! as plain JSON.

#![no_main]

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::require_accepted_seeds;
use nolishido_x402::{
    PaymentRequired, PaymentRequirements, X402Error, parse_payment_required,
    write_payment_signature,
};

/// The most characters of the header of a payment.
const MOST_WRITTEN_CHARACTERS: usize = 8_190;

const SEEDS: [(&str, &[u8]); 2] = [
    ("valid", include_bytes!("../seeds/payment_required/valid")),
    (
        "two_entries",
        include_bytes!("../seeds/payment_required/two_entries"),
    ),
];

fn call(input: &[u8]) -> Result<PaymentRequired, X402Error> {
    parse_payment_required(&STANDARD.encode(input))
}

/// Whether `seed` gives a way to pay, and the message of each can be written.
fn can_be_paid(seed: &[u8]) -> bool {
    call(seed).is_ok_and(|required| {
        let accepts = required.accepts();
        !accepts.is_empty()
            && accepts
                .iter()
                .all(|accepted| write_payment_signature(&required, accepted, "{}").is_ok())
    })
}

fn has_allowed_characters(accepted: &PaymentRequirements) -> bool {
    let amount = accepted.amount().as_str();
    let is_amount = |one: char| one.is_ascii_digit() || one == '.';
    let is_network = |one: char| one.is_ascii_alphanumeric() || "-_:".contains(one);
    amount.chars().all(is_amount) && accepted.network().chars().all(is_network)
}

/// Whether the message in `header` is read as plain JSON.
fn can_be_read_again(header: &str) -> bool {
    !matches!(parse_payment_required(header), Err(X402Error::NotPlainJson))
}

fuzz_target!(
    init: require_accepted_seeds("payment_required", &SEEDS, can_be_paid),
    |data: &[u8]| {
        let Ok(required) = call(data) else { return };
        for accepted in required.accepts() {
            assert!(has_allowed_characters(accepted), "a character is not allowed");
            if let Ok(payment) = write_payment_signature(&required, accepted, "{}") {
                let header = payment.as_str();
                assert!(header.len() <= MOST_WRITTEN_CHARACTERS, "the header is too long");
                assert!(can_be_read_again(header), "the message is not plain JSON");
            }
        }
    }
);
