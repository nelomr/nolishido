// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The download of an artifact from a loopback server: it gives the bytes sent when they are as many
//! as its size, and stops when there are more, when a time limit is over and at a redirect. A slow
//! answer takes at least 10 seconds, so the time tells a download that stopped from one that waited
//! for the end.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use tauri::async_runtime::block_on;

use super::super::super::limited_http_client::{LimitedHttpClient, TimeLimits};
use super::super::super::loopback_server::{response, serve, serve_slowly, serve_stalled};
use super::super::update_install_error::UpdateInstallError;
use super::download_artifact;
use crate::domain::{ReleaseLocation, UpdaterError};

/// Time limits that no answer of these tests reaches.
const AMPLE: TimeLimits = TimeLimits {
    total: Duration::from_mins(1),
    stall: Duration::from_mins(1),
};

/// The artifact of 1,000 bytes that `location` serves, downloaded within `limits` with the
/// process-default TLS provider installed.
fn downloaded(
    location: &ReleaseLocation,
    limits: TimeLimits,
) -> Result<Vec<u8>, UpdateInstallError> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let client = LimitedHttpClient::new(limits).expect("an HTTP client");
    let url = location.url("artifact").expect("a URL under the location");
    block_on(download_artifact(&client, &url, 1_000))
}

#[test]
fn artifact_longer_than_its_size_is_stopped_before_its_end() {
    let location = serve_stalled(vec![b'x'; 1_001], Duration::from_secs(10));
    let start = Instant::now();

    let result = downloaded(&location, AMPLE).map(|bytes| bytes.len());

    let taken = start.elapsed();
    assert!(
        matches!(
            result,
            Err(UpdateInstallError::Refused(
                UpdaterError::ArtifactSizeMismatch
            ))
        ),
        "an artifact with more than its 1,000 bytes must be refused for its size, got {result:?}"
    );
    assert!(
        taken < Duration::from_secs(5),
        "the download must stop before the end of the answer, not after {taken:?}"
    );
}

#[test]
fn artifact_of_exactly_its_size_is_downloaded() {
    let artifact: Vec<u8> = (0..=u8::MAX).cycle().take(1_000).collect();
    let served = artifact.clone();
    let location = serve(move |_| response("200 OK", "", &served));

    let result = downloaded(&location, AMPLE);

    assert!(
        result.as_ref().is_ok_and(|bytes| *bytes == artifact),
        "the download must give the 1,000 bytes sent, got {result:?}"
    );
}

#[test]
fn slow_download_is_cut_at_its_time_limit() {
    let limits = TimeLimits {
        total: Duration::from_millis(500),
        stall: Duration::from_mins(1),
    };
    let location = serve_slowly(200, Duration::from_millis(50));
    let start = Instant::now();

    let result = downloaded(&location, limits).map(|bytes| bytes.len());

    let taken = start.elapsed();
    assert!(
        matches!(result, Err(UpdateInstallError::Unavailable)),
        "an artifact still arriving after 500 ms must not be downloaded, got {result:?}"
    );
    assert!(
        (Duration::from_millis(500)..Duration::from_secs(5)).contains(&taken),
        "the download must stop when its 500 ms in all are over, not after {taken:?}"
    );
}

#[test]
fn stalled_download_is_cut() {
    let limits = TimeLimits {
        total: Duration::from_mins(1),
        stall: Duration::from_millis(500),
    };
    let location = serve_stalled(vec![b'x'; 100], Duration::from_secs(10));
    let start = Instant::now();

    let result = downloaded(&location, limits).map(|bytes| bytes.len());

    let taken = start.elapsed();
    assert!(
        matches!(result, Err(UpdateInstallError::Unavailable)),
        "an artifact with no byte for 500 ms must not be downloaded, got {result:?}"
    );
    assert!(
        (Duration::from_millis(500)..Duration::from_secs(5)).contains(&taken),
        "the download must stop after 500 ms without a byte, long before its minute in all, not \
         after {taken:?}"
    );
}

#[test]
fn redirect_of_the_artifact_is_not_followed() {
    let requests = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&requests);
    let other = serve(move |_| {
        counted.fetch_add(1, Ordering::SeqCst);
        response("200 OK", "", &[b'x'; 1_000])
    });
    let other_url = other.url("artifact").expect("a URL under the location");
    let location =
        serve(move |_| response("302 Found", &format!("Location: {other_url}\r\n"), b""));

    let result = downloaded(&location, AMPLE).map(|bytes| bytes.len());

    assert!(
        matches!(result, Err(UpdateInstallError::Unavailable)),
        "nothing must be downloaded through a redirect, got {result:?}"
    );
    assert_eq!(
        requests.load(Ordering::SeqCst),
        0,
        "the address of the redirect must not be asked"
    );
}
