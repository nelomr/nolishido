// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Update offer matches the verified manifest": what the updater plugin offers, against
//! a verified update to a newer release for the running target.

use std::collections::BTreeMap;

use nolishido_trust::Timestamp;
use url::Url;

use super::require_offer_match;
use crate::domain::{
    ReleaseManifest, ReleaseTarget, ReleaseVersion, TargetKey, UpdaterError, VerifiedUpdate,
};

/// The url of the running target in the verified manifest.
const TARGET_URL: &str = "https://releases.example.test/app/0.5.0/app-universal.app.tar.gz";
/// A well-formed url other than the running target's.
const ANOTHER_URL: &str = "https://releases.example.test/app/0.5.0/app-another.app.tar.gz";

/// The verified update to version `0.5.0`, whose running target is at `TARGET_URL`.
fn verified_update() -> VerifiedUpdate {
    let key = TargetKey::parse("darwin-aarch64").expect("a target key");
    let target = ReleaseTarget::new(TARGET_URL, [0; 32], 1).expect("a release target");
    let manifest = ReleaseManifest::new(
        ReleaseVersion::parse("0.5.0").expect("a release version"),
        BTreeMap::from([(key.clone(), target)]),
        "minisign public key".to_owned(),
        Timestamp::new(0),
        Timestamp::new(1),
    )
    .expect("a release manifest");
    VerifiedUpdate::new(&manifest, manifest.target(&key).expect("the listed target"))
}

#[test]
fn update_entry_pointing_at_another_url_installs_nothing() {
    let offered_url = Url::parse(ANOTHER_URL).expect("a url");

    let result = require_offer_match(&verified_update(), Some((&offered_url, "0.5.0")));

    assert!(
        matches!(result, Err(UpdaterError::UrlMismatch)),
        "expected UrlMismatch, got {result:?}"
    );
}

#[test]
fn update_entry_with_another_version_installs_nothing() {
    let offered_url = Url::parse(TARGET_URL).expect("a url");

    let result = require_offer_match(&verified_update(), Some((&offered_url, "0.6.0")));

    assert!(
        matches!(result, Err(UpdaterError::VersionMismatch)),
        "expected VersionMismatch, got {result:?}"
    );
}

#[test]
fn update_entry_that_offers_nothing_for_a_newer_release_installs_nothing() {
    let result = require_offer_match(&verified_update(), None);

    assert!(
        matches!(result, Err(UpdaterError::VersionMismatch)),
        "expected VersionMismatch, got {result:?}"
    );
}
