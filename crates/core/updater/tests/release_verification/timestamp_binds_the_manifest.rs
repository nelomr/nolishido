// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Timestamp binds the manifest".

use nolishido_updater::UpdaterError;
use serde_json::json;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, text, timestamp_binding, with};
use crate::trusted_root::NolishidoRoles;

#[test]
fn timestamp_for_another_manifest_is_refused() {
    let roles = NolishidoRoles::seeded();
    let another_manifest = text(with(manifest(), "notes", json!("Another release.")));
    let pair = ReleasePair::signed(
        &roles,
        &text(manifest()),
        &text(timestamp_binding(&another_manifest)),
    );

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampNotBound)),
        "expected TimestampNotBound, got {result:?}"
    );
}

#[test]
fn timestamp_with_another_version_is_refused() {
    let roles = NolishidoRoles::seeded();
    let manifest = text(manifest());
    let timestamp = with(timestamp_binding(&manifest), "version", json!("0.5.0"));
    let pair = ReleasePair::signed(&roles, &manifest, &text(timestamp));

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampNotBound)),
        "expected TimestampNotBound, got {result:?}"
    );
}
