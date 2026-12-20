// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root chain kept with the embedded root as floor".

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use nolishido_trust::AwsLcSha256;
use nolishido_updater::{UpdaterError, load_trust_roots};
use serde_json::Value;

use crate::fake_root_chain_file::FakeRootChainFile;
use crate::signed_envelope::{with_fake_algorithms, with_payload};
use crate::trusted_root::{NolishidoRoles, ROOT_EXPIRES_AT};
use crate::walked_update_check::primary_version;

/// The version of the trusted primary root `load_trust_roots` loads at start from the `embedded`
/// root envelope and `chain_file`.
fn loaded_root_version(
    embedded: &Value,
    chain_file: &FakeRootChainFile,
) -> Result<u64, UpdaterError> {
    let (roots, _) = with_fake_algorithms(|algorithms| {
        load_trust_roots(
            embedded.to_string().as_bytes(),
            chain_file,
            algorithms,
            &AwsLcSha256,
        )
    })?;
    Ok(primary_version(&roots))
}

#[test]
fn kept_chain_restores_the_rotated_root() {
    let root_1 = NolishidoRoles::seeded();
    let root_2 = NolishidoRoles::seeded_rotated();
    let chain_file = FakeRootChainFile::holding(&[root_2.root_envelope(
        2,
        ROOT_EXPIRES_AT,
        &[&root_1, &root_2],
    )]);

    let version = loaded_root_version(&root_1.embedded_root(), &chain_file);

    assert!(
        matches!(version, Ok(2)),
        "expected the trusted root version 2, got {version:?}"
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

    let versions = [
        &tampered,
        &FakeRootChainFile::Unreadable,
        &not_standard_base64,
        &failing_after_a_valid_root,
    ]
    .map(|chain_file| loaded_root_version(&embedded, chain_file));

    assert!(
        versions.iter().all(|version| matches!(version, Ok(1))),
        "expected the embedded root version 1 from a tampered, an unreadable, a not standard \
         base64 and a partly failing chain file, got {versions:?}"
    );
}
