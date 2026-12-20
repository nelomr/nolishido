// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Updates trust only the primary root".

use nolishido_trust::TrustError;
use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::NolishidoRoles;

#[test]
fn manifest_signed_through_another_root_offers_nothing() {
    let root_a = NolishidoRoles::seeded();
    let root_b = NolishidoRoles::seeded_apart();
    let pair = ReleasePair::valid(&root_b);

    let through_root_a = pair.verified_at(&root_a, NOW);

    assert!(
        matches!(
            through_root_a,
            Err(UpdaterError::Trust(TrustError::ThresholdNotMet))
        ),
        "expected Trust(ThresholdNotMet) against root A, got {through_root_a:?}"
    );
}
