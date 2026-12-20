// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Timestamp format", its signing scenario.

use nolishido_trust::TrustError;
use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, text, timestamp_binding};
use crate::signed_envelope::{TIMESTAMP_PAYLOAD_TYPE, signed_by};
use crate::trusted_root::NolishidoRoles;

#[test]
fn timestamp_signed_by_the_release_role_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair {
        timestamp: signed_by(
            &roles.release,
            TIMESTAMP_PAYLOAD_TYPE,
            &text(timestamp_binding(&text(manifest()))),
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
