// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A plain-HTTP server on a loopback port, with std only, for the tests of the adapters that make
//! requests: it answers at once with the bytes a test gives, slowly, byte by byte, or with a part
//! after which no byte comes.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use crate::domain::ReleaseLocation;

/// A response with `status`, extra `headers` and `body`, announcing its length and closing the
/// connection after it.
pub(super) fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

/// A 200 response whose body runs until the connection closes, with no length announced.
pub(super) fn unannounced_body(body: &[u8]) -> Vec<u8> {
    let mut bytes = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
    bytes.extend_from_slice(body);
    bytes
}

/// Serves `answer` on a loopback port: each connection gets the bytes `answer` gives for its
/// request target, and is closed with no response when they are empty. The returned location is
/// `/stable/` on that port.
pub(super) fn serve(answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> ReleaseLocation {
    listen(move |stream| answer_connection(stream, &answer))
}

/// Serves a slow answer on a loopback port: each connection gets a 200 response with no length
/// announced, whose body is `count` bytes sent one at a time with `wait` after each. The returned
/// location is `/stable/` on that port.
pub(super) fn serve_slowly(count: u32, wait: Duration) -> ReleaseLocation {
    listen(move |stream| answer_slowly(stream, count, wait))
}

/// Serves an answer that stalls on a loopback port: each connection gets a 200 response with no
/// length announced and `body`, then no byte for `hold`, and then its end. The returned location is
/// `/stable/` on that port.
pub(super) fn serve_stalled(body: Vec<u8>, hold: Duration) -> ReleaseLocation {
    listen(move |stream| answer_and_stall(stream, &body, hold))
}

/// Gives `handle` each connection to a loopback port, one after another. The returned location is
/// `/stable/` on that port.
fn listen(handle: impl Fn(TcpStream) + Send + 'static) -> ReleaseLocation {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let port = listener.local_addr().expect("the bound address").port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            handle(stream);
        }
    });
    ReleaseLocation::parse(&format!("http://127.0.0.1:{port}/stable/"))
        .expect("a loopback release location")
}

/// Reads the request head from `stream` and writes the bytes `answer` gives for its target.
fn answer_connection(mut stream: TcpStream, answer: &impl Fn(&str) -> Vec<u8>) {
    let target = request_target(&mut stream);
    // A client that refuses the body may close first; the failed write changes no outcome.
    let _ = stream.write_all(&answer(&target));
}

/// Reads the request head from `stream` and writes a body of `count` bytes, one at a time with
/// `wait` after each; it stops when the client has closed.
fn answer_slowly(mut stream: TcpStream, count: u32, wait: Duration) {
    request_target(&mut stream);
    let mut written = stream.write_all(&unannounced_body(b""));
    for _ in 0..count {
        if written.is_err() {
            return;
        }
        written = stream.write_all(b"x");
        thread::sleep(wait);
    }
}

/// Reads the request head from `stream`, writes `body` and keeps the connection open for `hold`.
fn answer_and_stall(mut stream: TcpStream, body: &[u8], hold: Duration) {
    request_target(&mut stream);
    if stream.write_all(&unannounced_body(body)).is_ok() {
        thread::sleep(hold);
    }
}

/// The request target of the request head read from `stream`.
fn request_target(stream: &mut TcpStream) -> String {
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|read| read == 1) {
        head.push(byte[0]);
    }
    String::from_utf8_lossy(&head)
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_owned()
}
