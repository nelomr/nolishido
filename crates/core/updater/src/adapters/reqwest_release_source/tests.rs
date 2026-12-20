// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release source against a plain-HTTP loopback server the test runs with std only: only a 404
//! fetches nothing; any other non-2xx status, a redirect and a transport error make the source
//! unavailable; a body over 1 MiB is refused; a 2xx response returns its body. Building the source
//! needs a process-default rustls provider. nextest runs each test in its own process, so the test
//! without a provider never sees one another test installed.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use super::ReqwestReleaseSource;
use crate::domain::ReleaseLocation;
use crate::ports::ReleaseSource;

/// The most bytes one fetch returns: 1 MiB.
const BODY_CAP: usize = 1024 * 1024;

/// The path fetched under the served location.
const PATH: &str = "root/2.json";

/// The request target of [`PATH`] under the served location `/stable/`.
const TARGET: &str = "/stable/root/2.json";

/// Installs the aws-lc-rs provider as the process default, as the app does before any TLS use.
fn install_provider() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

/// The release source for `location`, with the process-default provider installed.
fn source(location: ReleaseLocation) -> ReqwestReleaseSource {
    install_provider();
    ReqwestReleaseSource::new(location).expect("a release source")
}

/// A response with `status`, extra `headers` and `body`, announcing its length and closing the
/// connection after it.
fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

/// A 200 response whose body runs until the connection closes, with no length announced.
fn unannounced_body(body: &[u8]) -> Vec<u8> {
    let mut bytes = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
    bytes.extend_from_slice(body);
    bytes
}

/// Serves `answer` on a loopback port: each connection gets the bytes `answer` gives for its
/// request target, and is closed with no response when they are empty. The returned location is
/// `/stable/` on that port.
fn serve(answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> ReleaseLocation {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let port = listener.local_addr().expect("the bound address").port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer_connection(stream, &answer);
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

#[test]
fn not_found_fetches_nothing() {
    let location = serve(|_| response("404 Not Found", "", b""));

    assert!(
        matches!(source(location).fetch(PATH), Ok(None)),
        "a 404 must fetch nothing"
    );
}

#[test]
fn non_2xx_status_other_than_404_makes_the_source_unavailable() {
    for status in ["403 Forbidden", "503 Service Unavailable"] {
        let location = serve(move |_| response(status, "", b"refused"));

        assert!(
            source(location).fetch(PATH).is_err(),
            "{status} must make the release source unavailable"
        );
    }
}

#[test]
fn transport_error_makes_the_source_unavailable() {
    let location = serve(|_| Vec::new());

    assert!(
        source(location).fetch(PATH).is_err(),
        "a connection closed with no response must make the release source unavailable"
    );
}

#[test]
fn redirect_is_not_followed() {
    let location = serve(|target| {
        if target == TARGET {
            response("302 Found", "Location: /stable/moved.json\r\n", b"")
        } else {
            response("200 OK", "", b"followed")
        }
    });

    assert!(
        source(location).fetch(PATH).is_err(),
        "a redirect must not be followed and must make the release source unavailable"
    );
}

#[test]
fn body_over_one_mebibyte_is_refused() {
    let body = vec![b'x'; BODY_CAP + 1];
    for (form, bytes) in [
        ("announced", response("200 OK", "", &body)),
        ("unannounced", unannounced_body(&body)),
    ] {
        let location = serve(move |_| bytes.clone());

        assert!(
            source(location).fetch(PATH).is_err(),
            "an {form} body over 1 MiB must be refused"
        );
    }
}

#[test]
fn ok_response_returns_its_body() {
    for body in [b"root envelope".to_vec(), vec![b'x'; BODY_CAP]] {
        let served = body.clone();
        let location = serve(move |target| {
            if target == TARGET {
                response("200 OK", "", &served)
            } else {
                response("404 Not Found", "", b"")
            }
        });

        assert!(
            source(location).fetch(PATH).ok() == Some(Some(body.clone())),
            "a 200 at {TARGET} must return its body of {} bytes",
            body.len()
        );
    }
}

#[test]
fn source_without_a_process_default_tls_provider_is_not_built() {
    let location =
        ReleaseLocation::parse("http://127.0.0.1:8080/").expect("a loopback release location");

    assert!(
        ReqwestReleaseSource::new(location).is_err(),
        "with no process-default rustls provider the release source must not be built"
    );
}
