// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The limits of the HTTP client against a loopback server: a body with one byte more than its
//! limit is too long, and a body that keeps arriving is cut when the time in all is over.

use std::time::{Duration, Instant};

use tauri::async_runtime::block_on;

use super::super::loopback_server::{response, serve, serve_slowly, unannounced_body};
use super::{FetchError, LimitedHttpClient, TimeLimits};
use crate::domain::ReleaseLocation;

/// The length of the body that a request for at most `most` bytes from `location` gives within
/// `limits`, with the process-default TLS provider installed.
fn fetched_length(
    location: &ReleaseLocation,
    limits: TimeLimits,
    most: u64,
) -> Result<Option<usize>, FetchError> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let client = LimitedHttpClient::new(limits).expect("an HTTP client");
    let url = location.url("document").expect("a URL under the location");
    block_on(client.get(url, most)).map(|body| body.map(|bytes| bytes.len()))
}

#[test]
fn body_one_byte_over_its_limit_is_too_long() {
    let limits = TimeLimits {
        total: Duration::from_mins(1),
        stall: Duration::from_mins(1),
    };
    let body = [b'x'; 1_001];
    for (form, bytes) in [
        ("announced", response("200 OK", "", &body)),
        ("unannounced", unannounced_body(&body)),
    ] {
        let location = serve(move |_| bytes.clone());

        let result = fetched_length(&location, limits, 1_000);

        assert!(
            matches!(result, Err(FetchError::TooLong)),
            "an {form} body of 1,001 bytes must be too long for a limit of 1,000, got {result:?}"
        );
    }
}

/// The body would take 10 seconds, so the time tells a request that was cut from one that waited
/// for the end. No wait comes near the limit without a byte.
#[test]
fn body_that_never_ends_is_cut_at_the_time_limit() {
    let limits = TimeLimits {
        total: Duration::from_millis(500),
        stall: Duration::from_mins(1),
    };
    let location = serve_slowly(200, Duration::from_millis(50));
    let start = Instant::now();

    let result = fetched_length(&location, limits, 1_000);

    let taken = start.elapsed();
    assert!(
        matches!(result, Err(FetchError::Unavailable)),
        "a body still arriving after 500 ms must fail the request, got {result:?} in {taken:?}"
    );
    assert!(
        (Duration::from_millis(500)..Duration::from_secs(5)).contains(&taken),
        "the request must fail when its 500 ms are over, not after {taken:?}"
    );
}
