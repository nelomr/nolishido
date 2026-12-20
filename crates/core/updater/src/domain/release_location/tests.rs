// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `ReleaseLocation`: an `https` location is accepted, any other is refused except `http` to the
//! literal loopback hosts `127.0.0.1` and `[::1]` under `cfg(test)` (and the end-to-end cfg); a
//! location whose path does not end with `/`, or with userinfo, a query or a fragment, is refused;
//! `url` resolves the release paths under the location and has no url for a path that leaves it.

use url::Url;

use super::ReleaseLocation;

/// A location with a directory path, so that a path leaving it differs from one under it.
const LOCATION: &str = "https://releases.example.com/stable/";

#[test]
fn https_release_location_is_accepted() {
    assert!(
        ReleaseLocation::parse("https://releases.example.com").is_some(),
        "an https release location must be accepted"
    );
}

#[test]
fn release_location_other_than_https_or_loopback_http_is_refused() {
    for location in [
        "http://releases.example.com",
        "ftp://127.0.0.1",
        "http://localhost:8080",
        "http://127.0.0.2:8080",
    ] {
        assert_eq!(
            ReleaseLocation::parse(location),
            None,
            "{location} must be refused as a release location"
        );
    }
}

#[test]
fn loopback_http_release_location_is_accepted_under_cfg_test() {
    for location in ["http://127.0.0.1:8080", "http://[::1]:8080"] {
        assert!(
            ReleaseLocation::parse(location).is_some(),
            "{location} must be accepted as a release location under cfg(test)"
        );
    }
}

#[test]
fn release_location_whose_path_does_not_end_with_a_slash_is_refused() {
    assert_eq!(
        ReleaseLocation::parse("https://releases.example.com/stable"),
        None,
        "a release location whose path does not end with / must be refused"
    );
}

#[test]
fn release_location_with_userinfo_query_or_fragment_is_refused() {
    for location in [
        "https://releaser@releases.example.com/",
        "https://:p@releases.example.com/",
        "https://releases.example.com/?channel=stable",
        "https://releases.example.com/#stable",
    ] {
        assert_eq!(
            ReleaseLocation::parse(location),
            None,
            "{location} must be refused as a release location"
        );
    }
}

#[test]
fn release_paths_resolve_under_the_location() {
    for (path, expected) in [
        (
            "root/2.json",
            "https://releases.example.com/stable/root/2.json",
        ),
        (
            "app/timestamp.json",
            "https://releases.example.com/stable/app/timestamp.json",
        ),
        (
            "app/latest.json",
            "https://releases.example.com/stable/app/latest.json",
        ),
    ] {
        assert_eq!(
            ReleaseLocation::parse(LOCATION).and_then(|location| location.url(path)),
            Url::parse(expected).ok(),
            "{path} must resolve to {expected}"
        );
    }
}

#[test]
fn path_that_leaves_the_location_has_no_url() {
    let location = ReleaseLocation::parse(LOCATION);
    for path in [
        "../root/2.json",
        "/root/2.json",
        "https://elsewhere.example.com/stable/root/2.json",
        "//elsewhere.example.com/stable/root/2.json",
    ] {
        assert_eq!(
            location.as_ref().and_then(|location| location.url(path)),
            None,
            "{path} leaves {LOCATION}, so it must have no url"
        );
    }
}
