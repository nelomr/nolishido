// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Newest verified release is a floor". The app runs version `0.4.0` in every scenario.

use nolishido_updater::{ReleaseVersion, UpdaterError, VerifiedRelease};
use serde_json::json;

use crate::fake_release_source::FakeReleaseSource;
use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, with};
use crate::trusted_root::{NolishidoRoles, ROOT_EXPIRES_AT};
use crate::update_check::UpdateCheck;
use crate::walked_update_check::{primary_version, release_after_walk};

/// The update check of `pair` by the app running version `0.4.0`, which keeps `kept_manifest`.
fn check_keeping(kept_manifest: String, pair: &ReleasePair) -> UpdateCheck {
    UpdateCheck {
        kept_manifest: Some(kept_manifest),
        running_version: "0.4.0".to_owned(),
        ..UpdateCheck::of(pair)
    }
}

/// The release manifest envelope of `version` signed by the `release` keys of `roles`.
fn manifest_of(roles: &NolishidoRoles, version: &str) -> String {
    ReleasePair::of_version(roles, version).manifest.to_string()
}

#[test]
fn release_older_than_the_newest_verified_is_refused() {
    let roles = NolishidoRoles::seeded();
    let newest = UpdateCheck::of(&ReleasePair::of_version(&roles, "0.6.0"))
        .release_verified_at(&roles, NOW)
        .expect("the newest release is verified");
    let kept_manifest =
        String::from_utf8(newest.manifest_envelope().to_vec()).expect("the envelope is JSON text");
    let check = check_keeping(kept_manifest, &ReleasePair::of_version(&roles, "0.5.0"));

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn release_equal_to_the_newest_verified_is_offered() {
    let roles = NolishidoRoles::seeded();
    let check = check_keeping(
        manifest_of(&roles, "0.6.0"),
        &ReleasePair::of_version(&roles, "0.6.0"),
    );

    let offered = check
        .verified_at(&roles, NOW)
        .map(|update| update.version().clone());

    assert!(
        matches!(&offered, Ok(version) if Some(version) == ReleaseVersion::parse("0.6.0").as_ref()),
        "expected version 0.6.0 offered, got {offered:?}"
    );
}

#[test]
fn expired_kept_manifest_is_still_a_floor() {
    let roles = NolishidoRoles::seeded();
    let newest = with(manifest(), "version", json!("0.6.0"));
    let expired = ReleasePair::bound(&roles, with(newest, "expires_at", json!(NOW - 1))).manifest;
    let check = check_keeping(
        expired.to_string(),
        &ReleasePair::of_version(&roles, "0.5.0"),
    );

    let result = check.release_verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn kept_manifest_of_replaced_release_keys_is_no_floor() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let mut roots = root_1.trust_roots().expect("root version 1 verifies");
    let served_root_2 = root_2.root_envelope(2, ROOT_EXPIRES_AT, &[&root_1, &root_2]);
    let source = FakeReleaseSource::serving(&[("root/2.json", &served_root_2)]);
    let check = check_keeping(
        manifest_of(&root_1, "999.0.0"),
        &ReleasePair::of_version(&root_2, "0.5.0"),
    );

    let offered = release_after_walk(&mut roots, &source, &check, NOW)
        .and_then(VerifiedRelease::into_update)
        .map(|update| update.version().clone());

    assert!(
        matches!(&offered, Ok(version) if Some(version) == ReleaseVersion::parse("0.5.0").as_ref()),
        "expected version 0.5.0 offered, got {offered:?}"
    );
}

#[test]
fn kept_manifest_stays_a_floor_when_the_root_is_renewed_with_the_same_keys() {
    let roles = NolishidoRoles::seeded();
    let mut roots = roles.trust_roots().expect("root version 1 verifies");
    let renewed_root = roles.root_envelope(2, ROOT_EXPIRES_AT, &[&roles]);
    let source = FakeReleaseSource::serving(&[("root/2.json", &renewed_root)]);
    let check = check_keeping(
        manifest_of(&roles, "0.6.0"),
        &ReleasePair::of_version(&roles, "0.5.0"),
    );

    let result = release_after_walk(&mut roots, &source, &check, NOW);
    let root_version = primary_version(&roots);

    assert!(
        matches!((root_version, &result), (2, Err(UpdaterError::Rollback))),
        "expected root version 2 and Rollback, got version {root_version} and {result:?}"
    );
}
