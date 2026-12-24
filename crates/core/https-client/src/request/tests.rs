// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Address asked is exactly the one given": a host that is no plain name and a path
//! that would change the address are refused, and any other pair is kept as it is written. And the
//! payment of a request is not in what is printed of it.

use std::time::Duration;

use super::Request;
use crate::RequestError;

const TIME_LIMIT: Duration = Duration::from_secs(30);

/// The text of the address that `host` and `path` make.
fn address(host: &str, path: &str) -> Result<String, RequestError> {
    Request::new(path, TIME_LIMIT)
        .address(host)
        .map(String::from)
}

/// Each pair of host and path that is not refused for its address, with what it gave.
fn not_refused(asked: &[(&str, &str)]) -> Vec<String> {
    asked
        .iter()
        .map(|&(host, path)| (host, path, address(host, path)))
        .filter(|(_, _, given)| *given != Err(RequestError::AddressRefused))
        .map(|(host, path, given)| format!("host {host:?}, path {path:?}: {given:?}"))
        .collect()
}

#[test]
fn host_that_is_no_plain_name() {
    let accepted = not_refused(&[
        ("192.0.2.1", "/books"),
        ("[2001:db8::1]", "/books"),
        ("0x7f.1", "/books"),
        ("api.example.org:8443", "/books"),
        ("user@api.example.org", "/books"),
        ("API.example.org", "/books"),
        ("a{b.example", "/books"),
    ]);

    assert!(
        accepted.is_empty(),
        "each must be refused for its address: {accepted:#?}"
    );
}

#[test]
fn path_that_would_change_the_address() {
    let filling = "a".repeat(65_535 - "https://api.example.org/".len());
    let too_long = format!("/{filling}");

    let accepted = not_refused(&[
        ("api.example.org", "books"),
        ("api.example.org", ""),
        ("api.example.org", ":8443/books"),
        ("api.example.org", "/a/../books"),
        ("api.example.org", "/a b"),
        ("api.example.org", "/books#one"),
        ("api.example.org", &too_long),
    ]);

    assert!(
        accepted.is_empty(),
        "each must be refused for its address: {accepted:#?}"
    );
}

#[test]
fn path_with_a_query() {
    assert_eq!(
        address("api.example.org", "/v1/books?title=a%20b"),
        Ok("https://api.example.org/v1/books?title=a%20b".to_owned()),
        "the address must be the host and the path as they were given"
    );
}

#[test]
fn payment_printed_for_a_developer() {
    let payment = "c2lnbmVkLWJ5LWFub3RoZXI=";

    let value = Request::new("/books", TIME_LIMIT)
        .with_payment_signature(payment)
        .payment()
        .expect("a payment that can be sent")
        .expect("the payment that was given");

    assert_eq!(value, payment, "it must be the payment that is sent");
    let printed = format!("{value:?}");
    assert!(
        !printed.contains("c2lnbmVk"),
        "the payment is in what is printed: {printed}"
    );
}
