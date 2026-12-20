// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Update failures change nothing".

use nolishido_updater::UpdaterError;

use crate::fake_release_source::FakeReleaseSource;
use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::NolishidoRoles;
use crate::walked_update_check::checked_after_walk;

#[test]
fn unreachable_release_location_changes_nothing() {
    let roles = NolishidoRoles::seeded();
    let mut roots = roles.trust_roots().expect("root version 1 verifies");
    let pair = ReleasePair::valid(&roles);

    let result = checked_after_walk(&mut roots, &FakeReleaseSource::Unreachable, &pair, NOW);

    assert!(
        matches!(result, Err(UpdaterError::ReleaseUnavailable)),
        "expected ReleaseUnavailable, got {result:?}"
    );
}
