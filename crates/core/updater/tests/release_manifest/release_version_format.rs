// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release version format", its parse-stage scenarios.

use nolishido_updater::{ReleaseManifest, ReleaseVersion};
use serde_json::json;

use crate::release_manifest_payload::{bytes, manifest_with, not_refused_as_malformed};

/// The payload of the well-formed release manifest with `version`.
fn at_version(version: &str) -> Vec<u8> {
    bytes(manifest_with("version", json!(version)))
}

#[test]
fn version_with_a_pre_release_suffix_is_refused() {
    let not_refused = not_refused_as_malformed(vec![("0.4.0-beta.1", at_version("0.4.0-beta.1"))]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed, got {not_refused:?}"
    );
}

#[test]
fn version_in_a_non_canonical_form_is_refused() {
    let not_refused = not_refused_as_malformed(vec![
        ("leading zero 0.04.0", at_version("0.04.0")),
        ("v prefix v0.4.0", at_version("v0.4.0")),
        ("two components 0.4", at_version("0.4")),
        (
            "patch one past the largest u64",
            at_version("0.4.18446744073709551616"),
        ),
        ("build suffix 0.4.0+build.1", at_version("0.4.0+build.1")),
        ("leading space \" 0.4.0\"", at_version(" 0.4.0")),
        ("plus sign +0.4.0", at_version("+0.4.0")),
    ]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed for every case, got {not_refused:?}"
    );
}

#[test]
fn versions_compare_numerically() {
    let running = ReleaseVersion::parse("0.9.0");
    let read = ReleaseManifest::parse(&at_version("0.10.0"))
        .expect("a release manifest at version 0.10.0 is read");

    assert!(
        running
            .as_ref()
            .is_some_and(|running| read.version() > running),
        "expected the manifest version {:?} higher than the running version {running:?}",
        read.version()
    );
}

#[test]
fn version_is_named_as_major_minor_patch() {
    let shown = ReleaseVersion::parse("0.10.0").map(|version| version.to_string());

    assert_eq!(
        shown.as_deref(),
        Some("0.10.0"),
        "the version the update dialog names must read MAJOR.MINOR.PATCH"
    );
}
