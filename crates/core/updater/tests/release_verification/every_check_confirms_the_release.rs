// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Every check confirms the release", as far as the release documents tell: a check is
//! confirmed when `verify_release` answers a verified release, which may be no update for the running
//! app. An invisible character in the release notes does not stop the update.

use nolishido_updater::{ReleaseManifest, UpdaterError, VerifiedRelease};
use serde_json::json;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, text, timestamp_binding, with};
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

/// The version the app runs, but for the scenario of the missing target.
const RUNNING: &str = "0.5.0";

/// The update check of `pair` by the app running version `RUNNING`.
fn check_of_the_running_version(pair: &ReleasePair) -> UpdateCheck {
    UpdateCheck {
        running_version: RUNNING.to_owned(),
        ..UpdateCheck::of(pair)
    }
}

#[test]
fn release_of_the_running_version_confirms_the_check() {
    let roles = NolishidoRoles::seeded();
    let check = check_of_the_running_version(&ReleasePair::of_version(&roles, RUNNING));

    let confirmed = check
        .release_verified_at(&roles, NOW)
        .map(VerifiedRelease::into_update);

    assert!(
        matches!(confirmed, Ok(Err(UpdaterError::NotNewer))),
        "expected a confirmed check and no update to the running version, got {confirmed:?}"
    );
}

#[test]
fn release_without_a_target_for_the_platform_confirms_the_check() {
    let roles = NolishidoRoles::seeded();
    let check = UpdateCheck {
        running_target: "windows-x86_64".to_owned(),
        ..UpdateCheck::of(&ReleasePair::valid(&roles))
    };

    let confirmed = check
        .release_verified_at(&roles, NOW)
        .map(VerifiedRelease::into_update);

    assert!(
        matches!(confirmed, Ok(Err(UpdaterError::TargetMissing))),
        "expected a confirmed check and no update for a platform without a target, got {confirmed:?}"
    );
}

#[test]
fn expired_timestamp_fails_the_check_of_the_running_version() {
    let roles = NolishidoRoles::seeded();
    let manifest = text(with(manifest(), "version", json!(RUNNING)));
    let timestamp = with(timestamp_binding(&manifest), "version", json!(RUNNING));
    let expired = text(with(timestamp, "expires_at", json!(NOW - 1)));
    let check = check_of_the_running_version(&ReleasePair::signed(&roles, &manifest, &expired));

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampExpired)),
        "expected TimestampExpired, got {result:?}"
    );
}

#[test]
fn timestamp_of_another_manifest_fails_the_check_of_the_running_version() {
    let roles = NolishidoRoles::seeded();
    let manifest_of_running = with(manifest(), "version", json!(RUNNING));
    let another = with(
        manifest_of_running.clone(),
        "notes",
        json!("Another release."),
    );
    let timestamp = with(timestamp_binding(&text(another)), "version", json!(RUNNING));
    let check = check_of_the_running_version(&ReleasePair::signed(
        &roles,
        &text(manifest_of_running),
        &text(timestamp),
    ));

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampNotBound)),
        "expected TimestampNotBound, got {result:?}"
    );
}

#[test]
fn release_older_than_the_running_version_fails_the_check() {
    let roles = NolishidoRoles::seeded();
    let check = check_of_the_running_version(&ReleasePair::of_version(&roles, "0.4.0"));

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn kept_manifest_older_than_the_running_version_lowers_no_floor() {
    let roles = NolishidoRoles::seeded();
    let kept = ReleasePair::of_version(&roles, "0.4.0").manifest;
    let check = UpdateCheck {
        kept_manifest: Some(kept.to_string()),
        ..check_of_the_running_version(&ReleasePair::of_version(&roles, "0.4.5"))
    };

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn release_whose_notes_hold_an_invisible_character_is_offered() {
    let roles = NolishidoRoles::seeded();
    let notes = "Fixes the tray\u{200b} menu.";
    let manifest = with(manifest(), "notes", json!(notes));
    let read = ReleaseManifest::parse(text(manifest.clone()).as_bytes());
    let check = UpdateCheck::of(&ReleasePair::bound(&roles, manifest));

    let offered = check
        .release_verified_at(&roles, NOW)
        .map(VerifiedRelease::into_update);

    assert!(
        matches!(offered, Ok(Ok(_))),
        "expected a verified release and its update, got {offered:?}"
    );
    assert_eq!(
        read.expect("a release manifest").notes(),
        Some(notes),
        "the release manifest must give its notes as signed"
    );
}
