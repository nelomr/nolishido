// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release source against a plain-HTTP loopback server the test runs with std only: only a 404
//! fetches nothing; any other non-2xx status, a redirect and a transport error make the source
//! unavailable; a body over 1 MiB is refused; a 2xx response returns its body. Building the source
//! needs a process-default rustls provider. nextest runs each test in its own process, so the test
//! without a provider never sees one another test installed.

use super::super::loopback_server::{response, serve, unannounced_body};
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
