// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The addresses that a name given by data may be reached at. The lookup is a fake: no name is
//! looked up.

use std::future::ready;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use reqwest::dns::Resolve;

use super::PublicLookup;
use crate::RequestError;
use crate::loopback_server::run;

const NAME: &str = "books.example.org";

/// `text` as an address with its port.
fn address(text: &str) -> SocketAddr {
    text.parse().expect("an address")
}

#[test]
fn name_is_looked_up_once() {
    let public = vec![address("8.8.8.8:0"), address("[2001:200::1]:0")];
    let asked = Arc::new(Mutex::new(Vec::new()));
    let lookup = {
        let (public, asked) = (public.clone(), Arc::clone(&asked));
        PublicLookup::new(move |name| {
            let mut asked = asked.lock().expect("what was asked");
            asked.push(name);
            ready(Ok(if asked.len() == 1 {
                public.clone()
            } else {
                vec![address("127.0.0.1:0")]
            }))
        })
    };

    let given: Vec<_> = run(lookup.resolve(NAME.parse().expect("a name")))
        .expect("an answer in time")
        .expect("public addresses")
        .collect();

    let asked = asked.lock().expect("what was asked");
    assert_eq!(
        (given, asked.as_slice()),
        (public, [NAME.to_owned()].as_slice()),
        "the addresses must be those of the first lookup, and the name looked up once"
    );
}

#[test]
fn one_address_that_is_not_public_refuses_the_name() {
    let lookup =
        PublicLookup::new(|_| ready(Ok(vec![address("8.8.8.8:0"), address("10.0.0.1:0")])));

    let refusal = run(lookup.resolve(NAME.parse().expect("a name")))
        .expect("an answer in time")
        .err();

    assert_eq!(
        refusal.as_ref().and_then(|error| error.downcast_ref()),
        Some(&RequestError::HostNotPublic),
        "the name must be refused because the host is not public, got {refusal:?}"
    );
}
