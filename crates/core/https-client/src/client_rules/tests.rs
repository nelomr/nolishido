// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a request carries, how many times it is sent and what its failure tells, as a server on
//! this computer sees it.

use std::error::Error;
use std::future::ready;
use std::iter::{once, successors};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use reqwest::Url;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use tokio::time::{sleep, timeout};

use super::{client_rules, send};
use crate::loopback_server::{
    BlockedLookup, FAR, LoopbackServer, TICK, Then, answer, client, run, url,
};
use crate::{FixedHostClient, GivenHostClient, RequestError};

/// The status of the reply of `server` to a request for `path`.
async fn status(server: SocketAddr, path: &str) -> Result<u16, RequestError> {
    send(&client(FAR), url(server, path), FAR)
        .await
        .map(|reply| reply.status())
}

/// Asks `server` twice with one client. The first body is read to its end before the second
/// request, so its connection could serve again.
async fn ask_twice(server: &LoopbackServer) {
    let client = client(FAR);
    for _ in 0..2 {
        let reply = send(&client, url(server.address, "/books"), FAR).await;
        let body = reply.expect("a reply").body(1_000).await;
        body.expect("a body");
    }
}

/// A port of this computer where nobody listens any more. The system refuses a connection to it,
/// which it does not do while a socket that does not listen has the port.
fn port_where_nobody_listens() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a port")
}

/// The headers of the request `head` as `name: value`, in order, with each name in lower case.
fn headers(head: &str) -> Vec<String> {
    let mut headers: Vec<String> = head
        .lines()
        .skip(1)
        .take_while(|line| !line.is_empty())
        .map(|line| line.split_once(':').expect("a header"))
        .map(|(name, value)| format!("{}:{value}", name.to_lowercase()))
        .collect();
    headers.sort();
    headers
}

#[test]
fn headers_of_a_second_request() {
    let head = "200 OK\r\nContent-Length: 2\r\nSet-Cookie: reader=one";
    let (server, sent) = run(async {
        let server = LoopbackServer::start(answer(head, b"{}"), Then::KeepOpen).await;
        ask_twice(&server).await;
        let sent: Vec<_> = server.requests().iter().map(|head| headers(head)).collect();
        (server.address, sent)
    })
    .expect("two replies in time");

    let only = vec![
        "accept-encoding: identity".to_owned(),
        "accept: application/json".to_owned(),
        format!("host: {server}"),
    ];
    assert_eq!(
        sent,
        [only.clone(), only],
        "each of the two requests must have these headers and no other"
    );
}

#[test]
fn redirect_is_a_reply() {
    let seen = run(async {
        let other = LoopbackServer::start(answer("200 OK", b""), Then::Close).await;
        let head = format!(
            "302 Found\r\nContent-Length: 0\r\nLocation: {}",
            url(other.address, "/")
        );
        let server = LoopbackServer::start(answer(&head, b""), Then::Close).await;
        let status = status(server.address, "/books").await;
        (status, other.connections())
    });

    assert_eq!(
        seen,
        Ok((Ok(302), 0)),
        "the status must be that of the redirect, and the other server must see no connection"
    );
}

#[test]
fn connection_is_not_used_twice() {
    let connections = run(async {
        let head = "200 OK\r\nContent-Length: 2";
        let server = LoopbackServer::start(answer(head, b"{}"), Then::KeepOpen).await;
        ask_twice(&server).await;
        server.connections()
    });

    assert_eq!(
        connections,
        Ok(2),
        "each of the two requests must have a connection of its own"
    );
}

#[test]
fn request_with_no_reply_is_not_repeated() {
    let seen = run(async {
        let server = LoopbackServer::start(Vec::new(), Then::Close).await;
        let status = status(server.address, "/books").await;
        (status, server.requests().len())
    });

    assert_eq!(
        seen,
        Ok((Err(RequestError::NoReply), 1)),
        "the failure must be that no reply came, and the server must see one request"
    );
    assert!(
        !RequestError::NoReply.nothing_was_sent(),
        "the failure must say that the request may have left"
    );
}

#[test]
fn server_that_does_not_take_the_connection() {
    let failure = run(status(port_where_nobody_listens(), "/books"))
        .expect("a failure in time")
        .expect_err("nobody listens");

    assert!(
        failure.nothing_was_sent(),
        "{failure:?} must say that nothing was sent"
    );
}

#[test]
fn text_of_a_failure() {
    let failures = run(async {
        let closed = port_where_nobody_listens();
        let silent = LoopbackServer::start(Vec::new(), Then::Close).await.address;
        [
            (closed, status(closed, "/lighthouse").await),
            (silent, status(silent, "/lighthouse").await),
        ]
    })
    .expect("two failures in time");

    for (server, result) in failures {
        let failure = result.expect_err("no reply");
        let text = successors(Some(&failure as &dyn Error), |&error| error.source())
            .map(|error| format!("{error}\n{error:?}"))
            .collect::<Vec<_>>()
            .join("\n");
        for hidden in ["lighthouse", "127.0.0.1", &server.port().to_string()] {
            assert!(!text.contains(hidden), "{hidden} is in the text:\n{text}");
        }
    }
}

/// No provider is installed here, and each test has a process of its own under nextest.
#[test]
fn app_with_no_tls_provider() {
    let failures = [
        FixedHostClient::new("files.example.org").err(),
        GivenHostClient::new().err(),
    ];

    assert_eq!(
        failures,
        [Some(RequestError::TlsUnavailable); 2],
        "each client must fail with an error that says so"
    );
}

/// The time that a request sent after the end of its lookup has to arrive, on this computer.
const ARRIVAL: Duration = Duration::from_millis(200);

/// A resolver that blocks its thread and then gives `server` for every name.
struct BlockingResolver {
    lookup: Arc<BlockedLookup>,
    server: SocketAddr,
}

impl Resolve for BlockingResolver {
    fn resolve(&self, _: Name) -> Resolving {
        self.lookup.block();
        Box::pin(ready(Ok(Box::new(once(self.server)) as Addrs)))
    }
}

/// The lookup is released only once the request is dropped, so it ends after that.
#[test]
fn request_dropped_while_its_lookup_blocks() {
    let requests = run(async {
        let server = LoopbackServer::start(answer("200 OK", b""), Then::Close).await;
        let lookup = Arc::new(BlockedLookup::default());
        let resolver = BlockingResolver {
            lookup: Arc::clone(&lookup),
            server: server.address,
        };
        let client = client_rules().no_proxy().dns_resolver(resolver).build();
        let client = client.expect("a client");
        let address = format!("http://books.example.org:{}/books", server.address.port());
        let address = Url::parse(&address).expect("an address");

        let mut request = Box::pin(send(&client, address, FAR));
        while !lookup.has_begun() {
            let early = timeout(TICK, &mut request).await;
            assert!(early.is_err(), "the request must wait for its lookup");
        }
        drop(request);
        lookup.release();
        while !lookup.has_ended() {
            sleep(TICK).await;
        }
        sleep(ARRIVAL).await;
        server.requests()
    });

    assert_eq!(
        requests,
        Ok(Vec::new()),
        "a request that nobody waits for must not be sent when its lookup ends"
    );
}
