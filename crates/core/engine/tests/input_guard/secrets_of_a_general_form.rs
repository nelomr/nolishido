// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Private key written as a list of bytes" and "Opening of a private key".

use nolishido_engine::{InputGuard, TextRefusal};

use crate::byte_list::{bracketed, byte_numbers, indexed, signed_byte_numbers};
use crate::pem_text::{cut_opening_line, opening_line, pem_text};
use crate::verdict::other_verdicts;

#[test]
fn key_written_as_a_list_of_bytes() {
    let numbers = byte_numbers(64);
    let texts = [
        ("64 numbers", format!("my key is {}", bracketed(&numbers))),
        (
            "32 numbers",
            format!("my key is {}", bracketed(&byte_numbers(32))),
        ),
        (
            "line breaks between the numbers",
            format!("my key is [{}]", numbers.join(",\n")),
        ),
        (
            "other white space around the numbers",
            format!("my key is [ {}\t,\n]", numbers.join("\u{A0},\t")),
        ),
        ("braces", format!("my key is {{{}}}", numbers.join(", "))),
        (
            "a comma after the last number",
            format!("my key is [{},]", numbers.join(", ")),
        ),
        (
            "inside another brace, with text after it",
            format!("{{\"key\": {}}} is mine", bracketed(&numbers)),
        ),
        (
            "white space alone between the numbers",
            format!("my key is [{}]", numbers.join(" ")),
        ),
        ("parentheses", format!("my key is ({})", numbers.join(", "))),
        (
            "cut before its bracket",
            format!("my key is [{}", numbers.join(", ")),
        ),
        (
            "signed bytes",
            format!("my key is {}", bracketed(&signed_byte_numbers(64))),
        ),
        (
            "object of a typed array",
            format!("my key is {}", indexed(&numbers, ":")),
        ),
        (
            "object of a typed array, with a space after each colon",
            format!("my key is {}", indexed(&numbers, ": ")),
        ),
    ];

    let others = other_verdicts(&InputGuard::new(vec![]), &texts, Err(TextRefusal::Secret));

    assert!(
        others.is_empty(),
        "expected each refused as holding a secret, got {others:?}"
    );
}

#[test]
fn list_that_is_no_key() {
    let ending_in = |last: &str| {
        let mut numbers = byte_numbers(32);
        numbers[31] = last.to_owned();
        bracketed(&numbers)
    };
    let texts = [
        ("31 numbers", bracketed(&byte_numbers(31))),
        ("33 numbers", bracketed(&byte_numbers(33))),
        ("63 numbers", bracketed(&byte_numbers(63))),
        ("65 numbers", bracketed(&byte_numbers(65))),
        ("32 numbers, one of them 256", ending_in("256")),
        ("32 numbers, one of them -129", ending_in("-129")),
    ];

    let others = other_verdicts(&InputGuard::new(vec![]), &texts, Ok(()));

    assert!(others.is_empty(), "expected each admitted, got {others:?}");
}

#[test]
fn private_key_in_pem_form() {
    let texts = [
        (
            "no algorithm",
            format!("my key:\n{}\n", pem_text("PRIVATE KEY", "\n")),
        ),
        ("EC", pem_text("EC PRIVATE KEY", "\n")),
        (
            "ENCRYPTED, in the middle of one line",
            format!("is {} still good?", pem_text("ENCRYPTED PRIVATE KEY", " ")),
        ),
        (
            "an algorithm of no list",
            pem_text("SAMPLE ALGORITHM PRIVATE KEY", "\n"),
        ),
        (
            "nothing after the opening line",
            format!("my key: {}", opening_line("PRIVATE KEY")),
        ),
        (
            "no closing dashes",
            format!("my key: {}", cut_opening_line("EC PRIVATE KEY")),
        ),
        ("PGP", pem_text("PGP PRIVATE KEY BLOCK", "\n")),
        (
            "no-break spaces in the opening line",
            opening_line("EC PRIVATE KEY").replace(' ', "\u{A0}"),
        ),
        (
            "the spaces of an address",
            opening_line("EC PRIVATE KEY").replace(' ', "%20"),
        ),
        (
            "after a public key",
            [pem_text("PUBLIC KEY", "\n"), pem_text("PRIVATE KEY", "\n")].join("\n"),
        ),
    ];

    let others = other_verdicts(&InputGuard::new(vec![]), &texts, Err(TextRefusal::Secret));

    assert!(
        others.is_empty(),
        "expected each refused as holding a secret, got {others:?}"
    );
}

#[test]
fn public_key_in_pem_form() {
    let texts = [
        (
            "public key",
            format!(
                "not my private key, the other one:\n{}",
                pem_text("PUBLIC KEY", "\n")
            ),
        ),
        (
            "public key, with the words of a private one later on the same line",
            format!("{} and not my PRIVATE KEY", pem_text("PUBLIC KEY", " ")),
        ),
    ];

    let others = other_verdicts(&InputGuard::new(vec![]), &texts, Ok(()));

    assert!(others.is_empty(), "expected each admitted, got {others:?}");
}
