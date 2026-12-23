// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The limits of a body and the head of a reply, against a server on this computer. In each test
//! the limit of time that it looks at is [`SOON`], and any other is far beyond the time bound of the
//! test, so a failure within that bound comes from the first one.

use std::time::{Duration, Instant};

use crate::RequestError;
use crate::client_rules::send;
use crate::loopback_server::{FAR, LoopbackServer, Then, answer, client, run, url};

/// A limit of time that is over soon.
const SOON: Duration = Duration::from_millis(200);

/// The time between two bytes of a body with no end.
const BETWEEN_BYTES: Duration = Duration::from_millis(10);

/// The body, of at most 1,000 bytes, of a reply that is `answer` and then `then`, with the limits
/// `stall` without a byte and `total` in all.
async fn body(
    answer: Vec<u8>,
    then: Then,
    stall: Duration,
    total: Duration,
) -> Result<Vec<u8>, RequestError> {
    let server = LoopbackServer::start(answer, then).await;
    send(&client(stall), url(server.address, "/books"), total)
        .await?
        .body(1_000)
        .await
}

#[test]
fn body_one_byte_over_its_limit() {
    let lengths = ["200 OK\r\nContent-Length: 1001", "200 OK"].map(|head| {
        let received = body(answer(head, &[b'x'; 1_001]), Then::KeepOpen, FAR, FAR);
        run(async { received.await.map(|body| body.len()) })
    });

    assert_eq!(
        lengths,
        [
            Ok(Err(RequestError::BodyTooLong)),
            Ok(Err(RequestError::BodyTooLong))
        ],
        "1,001 bytes, announced and then not, must be refused while the server has not ended"
    );
}

#[test]
fn body_of_exactly_its_limit() {
    let sent = b"0123456789".repeat(100);
    let half = "0123456789".repeat(50);
    let chunks = format!("1f4\r\n{half}\r\n1f4\r\n{half}\r\n0\r\n\r\n");

    let received = [
        answer("200 OK\r\nContent-Length: 1000", &sent),
        answer("200 OK\r\nTransfer-Encoding: chunked", chunks.as_bytes()),
    ]
    .map(|answer| run(body(answer, Then::Close, FAR, FAR)));

    assert_eq!(
        received,
        [Ok(Ok(sent.clone())), Ok(Ok(sent))],
        "a body of 1,000 bytes, announced and then in chunks, must be given whole"
    );
}

#[test]
fn body_that_never_ends() {
    let start = Instant::now();

    let received = run(body(
        answer("200 OK", b""),
        Then::SendByteEvery(BETWEEN_BYTES),
        FAR,
        SOON,
    ));

    let taken = start.elapsed();
    assert_eq!(
        received,
        Ok(Err(RequestError::NoReply)),
        "a body still arriving when the time in all is over must fail"
    );
    assert!(taken >= SOON, "it failed after {taken:?}, before {SOON:?}");
}

#[test]
fn body_that_stops_arriving() {
    let start = Instant::now();

    let received = run(body(answer("200 OK", b"part"), Then::KeepOpen, SOON, FAR));

    let taken = start.elapsed();
    assert_eq!(
        received,
        Ok(Err(RequestError::NoReply)),
        "a body with no byte for its limit must fail before the time in all"
    );
    assert!(taken >= SOON, "it failed after {taken:?}, before {SOON:?}");
}

#[test]
fn body_cut_short() {
    let answer = answer("200 OK\r\nContent-Length: 100", &[b'x'; 50]);

    let received = run(body(answer, Then::Close, FAR, FAR));

    assert_eq!(
        received,
        Ok(Err(RequestError::NoReply)),
        "50 bytes of the 100 announced must give no body"
    );
}

#[test]
fn encoded_body() {
    let whole: &[u8] = b"{}";
    let received = [
        ("Content-Length: 2\r\nContent-Encoding: gzip", whole),
        ("Content-Length: 2\r\nContent-Encoding: identity", whole),
        ("Transfer-Encoding: gzip, chunked", b"2\r\n{}\r\n0\r\n\r\n"),
    ]
    .map(|(headers, sent)| {
        let head = format!("200 OK\r\n{headers}");
        run(body(answer(&head, sent), Then::Close, FAR, FAR))
    });

    assert_eq!(
        received,
        [
            Ok(Err(RequestError::BodyEncoded)),
            Ok(Err(RequestError::BodyEncoded)),
            Ok(Err(RequestError::BodyEncoded))
        ],
        "a body with any Content-Encoding, gzip and then identity, or a Transfer-Encoding with gzip \
         must be refused"
    );
}

#[test]
fn refusal_with_an_endless_body() {
    let head = "429 Too Many Requests\r\nContent-Type: text/html\r\nRetry-After: 30";

    let (status, content_type, retry_after) = run(async {
        let then = Then::SendByteEvery(BETWEEN_BYTES);
        let server = LoopbackServer::start(answer(head, b""), then).await;
        let reply = send(&client(FAR), url(server.address, "/books"), FAR).await;
        let reply = reply.expect("a reply");
        (
            reply.status(),
            reply.content_type().map(str::to_owned),
            reply.retry_after().map(str::to_owned),
        )
    })
    .expect("a head in time");

    assert_eq!(
        (status, content_type.as_deref(), retry_after.as_deref()),
        (429, Some("text/html"), Some("30")),
        "the head must be known with no byte of the body read"
    );
}
