// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root chain kept with the embedded root as floor".

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use nolishido_trust::AwsLcSha256;
use nolishido_updater::{UpdaterError, load_trust_roots, walk_root_chain};
use serde_json::Value;

use crate::fake_release_source::FakeReleaseSource;
use crate::fake_root_chain_file::FakeRootChainFile;
use crate::signed_envelope::{with_fake_algorithms, with_payload};
use crate::trusted_root::{NolishidoRoles, ROOT_EXPIRES_AT};
use crate::walked_update_check::primary_version;

/// The version of the trusted primary root and the envelopes kept after a start.
type Start = (u64, Vec<Vec<u8>>);

/// The start `load_trust_roots` makes from the `embedded` root envelope and `chain_file`.
fn loaded_at_start(
    embedded: &Value,
    chain_file: &FakeRootChainFile,
) -> Result<Start, UpdaterError> {
    let (roots, kept) = with_fake_algorithms(|algorithms| {
        load_trust_roots(
            embedded.to_string().as_bytes(),
            chain_file,
            algorithms,
            &AwsLcSha256,
        )
    })?;
    Ok((primary_version(&roots), kept))
}

/// Whether `start` trusts root `version` and keeps exactly `envelopes`, in order.
fn starts_with(start: &Result<Start, UpdaterError>, version: u64, envelopes: &[Value]) -> bool {
    let envelopes: Vec<Vec<u8>> = envelopes
        .iter()
        .map(|envelope| envelope.to_string().into_bytes())
        .collect();
    matches!(start, Ok((trusted, kept)) if *trusted == version && *kept == envelopes)
}

/// The version and the number of envelopes kept of `start`, for a failure message.
fn summary(start: &Result<Start, UpdaterError>) -> Result<(u64, usize), &UpdaterError> {
    start.as_ref().map(|(version, kept)| (*version, kept.len()))
}

/// The envelopes of root versions 2 and 3, each rotated from the one before, the first from the
/// embedded root version 1 of the roles `root_1`.
fn valid_rotations(root_1: &NolishidoRoles) -> [Value; 2] {
    let rotated = NolishidoRoles::seeded_rotated();
    [
        rotated.root_envelope(2, ROOT_EXPIRES_AT, &[root_1, &rotated]),
        rotated.root_envelope(3, ROOT_EXPIRES_AT, &[&rotated]),
    ]
}

#[test]
fn kept_chain_restores_the_rotated_root() {
    let root_1 = NolishidoRoles::seeded();
    let rotations = valid_rotations(&root_1);
    let chain_file = FakeRootChainFile::holding(&rotations);

    let loaded = loaded_at_start(&root_1.embedded_root(), &chain_file);

    assert!(
        starts_with(&loaded, 3, &rotations),
        "expected the trusted root version 3 and the envelopes of versions 2 and 3 kept in order, \
         got the version and envelopes kept {:?}",
        summary(&loaded)
    );
}

#[test]
fn tampered_chain_file_falls_back_to_the_embedded_root() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let other_roles = NolishidoRoles::seeded_apart();
    let rotated = root_2.root_envelope(2, ROOT_EXPIRES_AT, &[&root_1, &root_2]);
    let altered = with_payload(&rotated, &other_roles.root_metadata(2, ROOT_EXPIRES_AT));
    let unverifiable_3 = other_roles.root_envelope(3, ROOT_EXPIRES_AT, &[&other_roles]);
    let tampered = FakeRootChainFile::holding(&[altered]);
    let not_standard_base64 =
        FakeRootChainFile::holding_encoded(std::slice::from_ref(&rotated), &URL_SAFE_NO_PAD);
    let failing_after_a_valid_root = FakeRootChainFile::holding(&[rotated, unverifiable_3]);
    let embedded = root_1.embedded_root();

    let loaded = [
        &tampered,
        &FakeRootChainFile::Unreadable,
        &not_standard_base64,
        &failing_after_a_valid_root,
    ]
    .map(|chain_file| loaded_at_start(&embedded, chain_file));

    assert!(
        loaded.iter().all(|start| starts_with(start, 1, &[])),
        "expected the embedded root version 1 and no envelope kept from a tampered, an unreadable, \
         a not standard base64 and a partly failing chain file, got {:?}",
        loaded.each_ref().map(summary)
    );
}

#[test]
fn refused_root_version_is_not_kept() {
    let root_1 = NolishidoRoles::seeded();
    let other_roles = NolishidoRoles::seeded_apart();
    let mut roots = root_1.trust_roots().expect("root version 1 verifies");
    let rotations = valid_rotations(&root_1);
    let [served_root_2, served_root_3] = &rotations;
    let unverifiable_4 = other_roles.root_envelope(4, ROOT_EXPIRES_AT, &[&other_roles]);
    let source = FakeReleaseSource::serving(&[
        ("root/2.json", served_root_2),
        ("root/3.json", served_root_3),
        ("root/4.json", &unverifiable_4),
    ]);

    let (walked, _outcome) = with_fake_algorithms(|algorithms| {
        walk_root_chain(&mut roots, &source, algorithms, &AwsLcSha256)
    });
    let walked: Vec<Value> = walked
        .iter()
        .map(|envelope| serde_json::from_slice(envelope).expect("a served envelope is JSON"))
        .collect();
    let next_start = loaded_at_start(
        &root_1.embedded_root(),
        &FakeRootChainFile::holding(&walked),
    );

    assert!(
        walked == rotations,
        "expected only the envelopes of root versions 2 and 3 to keep, in order, got {} envelopes",
        walked.len()
    );
    assert!(
        starts_with(&next_start, 3, &rotations),
        "expected root version 3 and both envelopes kept at the next start, got the version and \
         envelopes kept {:?}",
        summary(&next_start)
    );
}
