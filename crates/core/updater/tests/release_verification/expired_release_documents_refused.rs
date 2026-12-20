// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Expired release documents refused", its expiry scenarios and its missing timestamp
//! scenario.

use nolishido_updater::UpdaterError;
use serde_json::json;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, text, timestamp_binding, with};
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

#[test]
fn expired_timestamp_is_refused() {
    let roles = NolishidoRoles::seeded();
    let manifest = text(manifest());
    let timestamp = with(timestamp_binding(&manifest), "expires_at", json!(NOW));
    let pair = ReleasePair::signed(&roles, &manifest, &text(timestamp));

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampExpired)),
        "expected TimestampExpired, got {result:?}"
    );
}

#[test]
fn expired_manifest_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::bound(&roles, with(manifest(), "expires_at", json!(NOW - 1)));

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::ManifestExpired)),
        "expected ManifestExpired, got {result:?}"
    );
}

#[test]
fn manifest_without_a_timestamp_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::valid(&roles);
    let check = UpdateCheck {
        timestamp: None,
        ..UpdateCheck::of(&pair)
    };

    let result = check.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TimestampMissing)),
        "expected TimestampMissing, got {result:?}"
    );
}
