// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The limits of a body, the head of a reply and its headers of a payment, against a server on this
//! computer. In each test the limit of time that it looks at is [`SOON`], and any other is far
//! beyond the time bound of the test, so a failure within that bound comes from the first one.

use std::time::{Duration, Instant};

use crate::RequestError;
use crate::client_rules::send;
use crate::loopback_server::{
    FAR, LoopbackServer, NEXT_TO_PAYMENT_CHARACTERS, Then, answer, client, payment_text, run, url,
};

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
    send(&client(stall), url(server.address, "/books"), None, total)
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
        let reply = send(&client(FAR), url(server.address, "/books"), None, FAR).await;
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

/// The terms and then the settlement that a reply gives, when each is there.
type PaymentHeaders = (Option<String>, Option<String>);

/// What the reply of a server gives whose head is `head`, and whose body does not arrive.
fn payment_headers(head: &str) -> PaymentHeaders {
    run(async {
        let server = LoopbackServer::start(answer(head, b""), Then::KeepOpen).await;
        let reply = send(&client(FAR), url(server.address, "/books"), None, FAR).await;
        let reply = reply.expect("a reply");
        (
            reply.payment_required().map(str::to_owned),
            reply.payment_response().map(str::to_owned),
        )
    })
    .expect("a head in time")
}

/// The terms that a reply gives when its `PAYMENT-REQUIRED` is `text`.
fn terms(text: &str) -> Option<String> {
    payment_headers(&format!("402 Payment Required\r\nPAYMENT-REQUIRED: {text}")).0
}

#[test]
fn two_headers_of_a_payment() {
    let given = [
        "402 Payment Required\r\nPAYMENT-REQUIRED: dGVybXM=",
        "200 OK\r\nPayment-Response: c2V0dGxlZA==",
        "200 OK",
    ]
    .map(payment_headers);

    assert_eq!(
        given,
        [
            (Some("dGVybXM=".to_owned()), None),
            (None, Some("c2V0dGxlZA==".to_owned())),
            (None, None)
        ],
        "the first must give only the terms, the second only the settlement, and the third none"
    );
}

#[test]
fn header_that_is_there_twice() {
    let given = [
        "402 Payment Required\r\nPAYMENT-REQUIRED: dGVybXM=\r\nPAYMENT-REQUIRED: dGVybXM=",
        "402 Payment Required\r\nPAYMENT-REQUIRED: dGVybXM=\r\nPAYMENT-REQUIRED: b3RoZXI=",
        "200 OK\r\nPAYMENT-RESPONSE: c2V0dGxlZA==\r\nPAYMENT-RESPONSE: c2V0dGxlZA==",
    ]
    .map(payment_headers);

    assert_eq!(
        given,
        [(None, None), (None, None), (None, None)],
        "a header that is there twice, with the same text or with two, must not be given"
    );
}

#[test]
fn header_that_is_no_base64_text() {
    let named = [
        "",
        "dGVybXM=, dGVybXM=",
        "dGVy bXM=",
        "dGVy_bXM",
        "dGVy\u{e9}",
    ]
    .map(str::to_owned);
    let next_to = NEXT_TO_PAYMENT_CHARACTERS
        .chars()
        .map(|character| format!("dGVy{character}bXM"));

    let given: Vec<_> = named
        .into_iter()
        .chain(next_to)
        .filter_map(|text| terms(&text))
        .collect();

    assert!(given.is_empty(), "none must be given, got {given:?}");
}

#[test]
fn longest_header() {
    let longest = payment_text(16_384);

    let given = [&longest, &payment_text(16_385)].map(|text| terms(text));

    let lengths = given.each_ref().map(|text| text.as_ref().map(String::len));
    assert!(
        given == [Some(longest), None],
        "16,384 letters must be given as they came and 16,385 must not, got the lengths {lengths:?}"
    );
}
