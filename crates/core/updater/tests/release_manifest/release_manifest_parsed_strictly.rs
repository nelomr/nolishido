// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release manifest parsed strictly", its parse-stage scenarios.

use nolishido_updater::ReleaseManifest;
use serde_json::{Map, Value, json};

use crate::release_manifest_payload::{
    DARWIN_AARCH64, DARWIN_AARCH64_SIZE, VERSION, bytes, darwin_aarch64_target,
    darwin_aarch64_target_held, darwin_aarch64_target_read, manifest, manifest_with,
    not_refused_as_malformed, target, text,
};

/// The well-formed release manifest text with `fragment` (a member and its value) inserted before
/// the first occurrence of `before`, so the member `fragment` names is held twice.
fn with_member_repeated(before: &str, fragment: &str) -> Vec<u8> {
    text(manifest())
        .replacen(before, &format!("{fragment},{before}"), 1)
        .into_bytes()
}

/// The well-formed release manifest whose `targets` lists exactly `targets`.
fn with_targets(targets: Map<String, Value>) -> Map<String, Value> {
    manifest_with("targets", Value::Object(targets))
}

#[test]
fn release_manifest_with_a_duplicate_member_or_target_key_is_refused() {
    let darwin_target = darwin_aarch64_target();

    let not_refused = not_refused_as_malformed(vec![
        (
            "version held twice",
            with_member_repeated(r#""version":"#, &format!(r#""version":"{VERSION}""#)),
        ),
        (
            "size held twice in a target",
            with_member_repeated(r#""size":"#, &format!(r#""size":{DARWIN_AARCH64_SIZE}"#)),
        ),
        (
            "darwin-aarch64 held twice in targets",
            with_member_repeated(
                &format!(r#""{DARWIN_AARCH64}":"#),
                &format!(r#""{DARWIN_AARCH64}":{darwin_target}"#),
            ),
        ),
    ]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed for every case, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_target_key_not_of_the_form_os_arch_is_refused() {
    let listing = |key: &str| {
        let mut targets = Map::new();
        targets.insert(key.to_owned(), darwin_aarch64_target());
        bytes(with_targets(targets))
    };

    let not_refused = not_refused_as_malformed(vec![
        ("darwin", listing("darwin")),
        ("Darwin-aarch64", listing("Darwin-aarch64")),
        ("darwin_aarch64", listing("darwin_aarch64")),
    ]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed for every case, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_without_targets_is_refused() {
    let not_refused = not_refused_as_malformed(vec![(
        "targets an empty object",
        bytes(with_targets(Map::new())),
    )]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_with_an_empty_minisign_public_key_is_refused() {
    let not_refused = not_refused_as_malformed(vec![(
        "minisign_public_key the empty string",
        bytes(manifest_with("minisign_public_key", json!(""))),
    )]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_with_an_unknown_well_formed_target_key_is_accepted() {
    // One payload per unknown key, so a refusal of one key never hides the other.
    let listing_also = |key: &str| {
        let mut targets = Map::new();
        targets.insert(DARWIN_AARCH64.to_owned(), darwin_aarch64_target());
        targets.insert(
            key.to_owned(),
            target(
                &format!("https://releases.example.test/app/0.4.0/app-{key}.tar.gz"),
                &"ff".repeat(32),
                7,
            ),
        );
        bytes(with_targets(targets))
    };

    let not_accepted: Vec<_> = ["linux-riscv64", "linux-x86_64"]
        .into_iter()
        .map(|key| {
            let read = ReleaseManifest::parse(&listing_also(key))
                .map(|read| darwin_aarch64_target_read(&read));
            (key, read)
        })
        .filter(
            |(_, read)| !matches!(read, Ok(Some(held)) if *held == darwin_aarch64_target_held()),
        )
        .collect();

    assert!(
        not_accepted.is_empty(),
        "expected each manifest accepted with its darwin-aarch64 target, got {not_accepted:?}"
    );
}
