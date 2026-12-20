// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release manifest signed only by the primary root's release role".

use nolishido_trust::TrustError;
use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, text};
use crate::signed_envelope::{RELEASE_MANIFEST_PAYLOAD_TYPE, signed_by, unsigned};
use crate::trusted_root::NolishidoRoles;

#[test]
fn manifest_signed_by_the_registry_role_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair {
        manifest: signed_by(
            &roles.registry,
            RELEASE_MANIFEST_PAYLOAD_TYPE,
            &text(manifest()),
        ),
        ..ReleasePair::valid(&roles)
    };

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(
            result,
            Err(UpdaterError::Trust(TrustError::ThresholdNotMet))
        ),
        "expected Trust(ThresholdNotMet), got {result:?}"
    );
}

#[test]
fn unsigned_manifest_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair {
        manifest: unsigned(RELEASE_MANIFEST_PAYLOAD_TYPE, &text(manifest())),
        ..ReleasePair::valid(&roles)
    };

    let result = pair.verified_at(&roles, NOW);

    assert!(
        matches!(
            result,
            Err(UpdaterError::Trust(TrustError::ThresholdNotMet))
        ),
        "expected Trust(ThresholdNotMet), got {result:?}"
    );
}
