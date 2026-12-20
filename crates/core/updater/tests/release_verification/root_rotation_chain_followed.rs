// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root rotation chain followed", and the walk's bound: one walk applies at most 64
//! rotations.

use nolishido_trust::{AwsLcSha256, TrustError};
use nolishido_updater::{UpdaterError, walk_root_chain};

use crate::fake_release_source::FakeReleaseSource;
use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::{NolishidoRoles, ROOT_EXPIRES_AT};
use crate::walked_update_check::{checked_after_walk, primary_version};

/// The most rotations one walk applies.
const MAX_WALK_ROTATIONS: u64 = 64;

#[test]
fn rotated_release_key_is_used_after_the_walk() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let mut roots = root_1.trust_roots().expect("root version 1 verifies");
    let served_root_2 = root_2.root_envelope(2, ROOT_EXPIRES_AT, &[&root_1, &root_2]);
    let source = FakeReleaseSource::serving(&[("root/2.json", &served_root_2)]);
    let pair = ReleasePair::valid(&root_2);

    let result = checked_after_walk(&mut roots, &source, &pair, NOW);
    let version = primary_version(&roots);

    assert!(
        matches!((version, &result), (2, Ok(_))),
        "expected root version 2 and the manifest accepted, got version {version} and {result:?}"
    );
}

#[test]
fn revoked_release_key_is_refused_after_the_walk() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let mut roots = root_1.trust_roots().expect("root version 1 verifies");
    let served_root_2 = root_2.root_envelope(2, ROOT_EXPIRES_AT, &[&root_1, &root_2]);
    let source = FakeReleaseSource::serving(&[("root/2.json", &served_root_2)]);
    let pair = ReleasePair::valid(&root_1);

    let result = checked_after_walk(&mut roots, &source, &pair, NOW);

    assert!(
        matches!(
            result,
            Err(UpdaterError::Trust(TrustError::ThresholdNotMet))
        ),
        "expected Trust(ThresholdNotMet) for the version 1 release key, got {result:?}"
    );
}

#[test]
fn root_version_that_fails_to_verify_stops_the_walk() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let mut roots = root_1.trust_roots().expect("root version 1 verifies");
    let served_root_2 = root_2.root_envelope(2, ROOT_EXPIRES_AT, &[&root_2]);
    let source = FakeReleaseSource::serving(&[("root/2.json", &served_root_2)]);
    let pair = ReleasePair::valid(&root_1);

    let result = checked_after_walk(&mut roots, &source, &pair, NOW);
    let version = primary_version(&roots);

    assert!(
        matches!((version, &result), (1, Ok(_))),
        "expected root version 1 kept and the check continued with it, got version {version} and \
         {result:?}"
    );
}

#[test]
fn walk_stops_after_64_rotations() {
    let roles = NolishidoRoles::seeded();
    let mut roots = roles.trust_roots().expect("root version 1 verifies");
    let last_served = MAX_WALK_ROTATIONS + 2;
    let source = FakeReleaseSource::Serving(
        (2..=last_served)
            .map(|version| {
                let envelope = roles.root_envelope(version, ROOT_EXPIRES_AT, &[&roles]);
                (
                    format!("root/{version}.json"),
                    envelope.to_string().into_bytes(),
                )
            })
            .collect(),
    );

    let (_rotated, _outcome) = with_fake_algorithms(|algorithms| {
        walk_root_chain(&mut roots, &source, algorithms, &AwsLcSha256)
    });
    let version = primary_version(&roots);

    assert_eq!(
        version,
        1 + MAX_WALK_ROTATIONS,
        "with root versions 2 to {last_served} served, the walk must stop after \
         {MAX_WALK_ROTATIONS} rotations"
    );
}
