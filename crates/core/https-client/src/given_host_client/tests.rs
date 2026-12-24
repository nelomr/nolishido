// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A host named by data: this computer is never reached, and neither is the proxy of the system.
//! The lookup is a fake, except for `localhost`, which the system answers with no query on the
//! network: no other name is looked up. A payment that cannot be sent is refused before the lookup.

use std::future::ready;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::Url;
use tokio::time::sleep;

use super::GivenHostClient;
use crate::client_rules::send;
use crate::loopback_server::{
    BlockedLookup, FAR, LoopbackServer, NEXT_TO_PAYMENT_CHARACTERS, TICK, Then, answer,
    is_beside_proxy, payment_text, run, run_beside_proxy,
};
use crate::{Request, RequestError};

/// A client for which every name gives `127.0.0.1`.
fn client_that_finds_this_computer() -> GivenHostClient {
    GivenHostClient::with_lookup(|_| ready(Ok(vec![SocketAddr::from((Ipv4Addr::LOCALHOST, 0))])))
        .expect("a client")
}

#[test]
fn server_of_this_computer_gets_no_connection() {
    let seen = run(async {
        let server = LoopbackServer::start(answer("200 OK", b""), Then::Close).await;
        let address = format!("https://books.example.org:{}/books", server.address.port());
        let address = Url::parse(&address).expect("an address");
        let client = client_that_finds_this_computer().client;
        let reply = send(&client, address, None, Duration::from_secs(1)).await;
        (reply.map(|reply| reply.status()), server.connections())
    });

    assert_eq!(
        seen,
        Ok((Err(RequestError::HostNotPublic), 0)),
        "the host must be refused as not public, and the server must see no connection"
    );
    assert!(
        RequestError::HostNotPublic.nothing_was_sent(),
        "the refusal must say that nothing was sent"
    );
}

/// The client is the one that a caller gets, with the lookup of the system.
#[test]
fn name_that_the_system_gives_to_this_computer_is_refused() {
    let reply = run(async {
        let client = GivenHostClient::new().expect("a client");
        let reply = client.get("localhost", &Request::new("/books", FAR)).await;
        reply.map(|reply| reply.status())
    });

    assert_eq!(
        reply,
        Ok(Err(RequestError::HostNotPublic)),
        "localhost must be refused as not public"
    );
}

#[test]
fn host_named_by_data_beside_a_proxy() {
    if is_beside_proxy() {
        let reply = run(async {
            let client = client_that_finds_this_computer();
            let reply = client
                .get("books.example.org", &Request::new("/books", FAR))
                .await;
            reply.map(|reply| reply.status())
        });
        assert_eq!(
            reply,
            Ok(Err(RequestError::HostNotPublic)),
            "the host must be refused as not public"
        );
        return;
    }

    let (connections, (passed, written)) = run(async {
        let proxy = LoopbackServer::start(answer("200 OK", b""), Then::AnswerNoTls).await;
        let test = "given_host_client::tests::host_named_by_data_beside_a_proxy";
        let beside = run_beside_proxy(test, proxy.address).await;
        (proxy.connections(), beside)
    })
    .expect("an end in time");

    assert_eq!(
        connections, 0,
        "the proxy must see no connection; the request wrote:\n{written}"
    );
    assert!(passed, "the request beside the proxy failed:\n{written}");
}

/// The runtime has one thread. The other task ends once it has seen the lookup block, so it can end
/// only while that thread is free.
#[test]
fn lookup_that_blocks_for_longer_than_the_limit() {
    let lookup = Arc::new(BlockedLookup::default());
    let (blocked, watched) = (Arc::clone(&lookup), Arc::clone(&lookup));

    let seen = run(async {
        let client = GivenHostClient::with_lookup(move |_| {
            blocked.block();
            ready(Ok(vec![SocketAddr::from((Ipv4Addr::LOCALHOST, 0))]))
        })
        .expect("a client");
        let other = tokio::spawn(async move {
            while !watched.is_blocking() {
                sleep(TICK).await;
            }
        });
        let request = Request::new("/books", Duration::from_millis(300));
        let reply = client.get("books.example.org", &request).await;
        (
            reply.map(|reply| reply.status()),
            lookup.is_blocking(),
            other.is_finished(),
        )
    });

    assert_eq!(
        seen,
        Ok((Err(RequestError::NoReply), true, true)),
        "no reply must have come, with the lookup still blocking and the other task gone on"
    );
}

/// The texts of which a request makes no payment.
fn texts_that_are_no_payment() -> Vec<String> {
    let mut texts = [
        "",
        "a b",
        "a,b",
        "a-b",
        "a\u{e9}",
        "a\n",
        "a\r\nHost: other.example",
    ]
    .map(str::to_owned)
    .to_vec();
    texts.push(payment_text(8_191));
    texts.extend(
        NEXT_TO_PAYMENT_CHARACTERS
            .chars()
            .map(|character| format!("a{character}b")),
    );
    texts
}

#[test]
fn text_that_is_no_payment() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let noted = Arc::clone(&asked);

    let not_refused = run(async {
        let client = GivenHostClient::with_lookup(move |name| {
            noted.lock().expect("what was asked").push(name);
            ready(Ok(vec![SocketAddr::from((Ipv4Addr::LOCALHOST, 0))]))
        })
        .expect("a client");
        let mut not_refused = Vec::new();
        for text in texts_that_are_no_payment() {
            let request = Request::new("/books", FAR).with_payment_signature(&text);
            let reply = client.get("books.example.org", &request).await;
            let failure = reply.err();
            if failure != Some(RequestError::HeaderRefused) {
                let start: String = text.chars().take(30).collect();
                not_refused.push(format!("{start:?}, {} bytes: {failure:?}", text.len()));
            }
        }
        not_refused
    })
    .expect("an end in time");

    assert!(
        not_refused.is_empty(),
        "each must be refused because its header cannot be sent: {not_refused:#?}"
    );
    assert!(
        RequestError::HeaderRefused.nothing_was_sent(),
        "the refusal must say that nothing was sent"
    );
    let asked = asked.lock().expect("what was asked");
    assert!(asked.is_empty(), "no name must be looked up, got {asked:?}");
}
