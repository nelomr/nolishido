// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release manifest format", its parse-stage scenarios.

use nolishido_trust::Timestamp;
use nolishido_updater::{ReleaseManifest, ReleaseVersion};
use serde_json::{Value, json};

use crate::release_manifest_payload::{
    DARWIN_AARCH64, DARWIN_AARCH64_SHA256_HEX, DARWIN_AARCH64_SIZE, DARWIN_AARCH64_URL, EXPIRES_AT,
    MINISIGN_PUBLIC_KEY, NOTES, PUBLISHED_AT, VERSION, bytes, darwin_aarch64_target_held,
    darwin_aarch64_target_read, manifest, not_refused_as_malformed, target,
};

#[test]
fn well_formed_release_manifest_is_read() {
    let read = ReleaseManifest::parse(&bytes(manifest()))
        .expect("the well-formed release manifest is read");

    let version = ReleaseVersion::parse(VERSION);
    assert_eq!(
        darwin_aarch64_target_read(&read),
        Some(darwin_aarch64_target_held())
    );
    assert_eq!(
        (
            Some(read.version()),
            read.minisign_public_key(),
            read.published_at(),
            read.expires_at(),
            read.notes(),
        ),
        (
            version.as_ref(),
            MINISIGN_PUBLIC_KEY,
            Timestamp::new(PUBLISHED_AT),
            Timestamp::new(EXPIRES_AT),
            Some(NOTES),
        )
    );
}

#[test]
fn release_manifest_with_an_unknown_member_is_refused() {
    let comment = json!("not defined by the format");
    let mut at_top_level = manifest();
    at_top_level.insert("comment".to_owned(), comment.clone());
    let mut in_a_target = manifest();
    in_a_target["targets"][DARWIN_AARCH64]["comment"] = comment;

    let not_refused = not_refused_as_malformed(vec![
        ("member at the top level", bytes(at_top_level)),
        ("member in a target", bytes(in_a_target)),
    ]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed for every case, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_target_with_a_malformed_field_is_refused() {
    let with_target = |value: Value| {
        let mut payload = manifest();
        payload["targets"][DARWIN_AARCH64] = value;
        bytes(payload)
    };
    let with_url =
        |url: &str| with_target(target(url, DARWIN_AARCH64_SHA256_HEX, DARWIN_AARCH64_SIZE));
    let with_size = |size: Value| {
        with_target(json!({
            "url": DARWIN_AARCH64_URL,
            "sha256": DARWIN_AARCH64_SHA256_HEX,
            "size": size,
        }))
    };
    let http_url = DARWIN_AARCH64_URL.replacen("https://", "http://", 1);
    let userinfo_url = DARWIN_AARCH64_URL.replacen("https://", "https://user@", 1);
    let upper_case_sha256 = DARWIN_AARCH64_SHA256_HEX.to_uppercase();
    let short_sha256 = &DARWIN_AARCH64_SHA256_HEX[..62];

    let not_refused = not_refused_as_malformed(vec![
        ("url not HTTPS", with_url(&http_url)),
        ("url with userinfo", with_url(&userinfo_url)),
        // WHATWG parsing (the `url` crate) refuses an empty host for `https`; `https:///x` would
        // read `x` as the host.
        ("url with no host", with_url("https:///")),
        (
            "sha256 in upper-case hex",
            with_target(target(
                DARWIN_AARCH64_URL,
                &upper_case_sha256,
                DARWIN_AARCH64_SIZE,
            )),
        ),
        (
            "sha256 of 62 hex digits",
            with_target(target(
                DARWIN_AARCH64_URL,
                short_sha256,
                DARWIN_AARCH64_SIZE,
            )),
        ),
        ("size 0", with_size(json!(0))),
        ("size -1", with_size(json!(-1))),
        ("size 1.5", with_size(json!(1.5))),
    ]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed for every case, got {not_refused:?}"
    );
}
