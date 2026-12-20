// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Expired trusted root offers no update".

use nolishido_trust::{MetadataKind, TrustError};
use nolishido_updater::{UpdaterError, VerifiedUpdate};

use crate::fake_release_source::FakeReleaseSource;
use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::{NolishidoRoles, ROOT_EXPIRES_AT};
use crate::walked_update_check::checked_after_walk;

/// What the update check of `pair` at `NOW` answers after the walk over `source`, from the
/// Nolishido root of `roles` whose root metadata version 1 expires at `expires_at`.
fn checked_from_root_expiring_at(
    roles: &NolishidoRoles,
    expires_at: u64,
    source: &FakeReleaseSource,
    pair: &ReleasePair,
) -> Result<VerifiedUpdate, UpdaterError> {
    let mut roots = roles.trust_roots_expiring_at(expires_at)?;
    checked_after_walk(&mut roots, source, pair, NOW)
}

#[test]
fn expired_root_offers_nothing() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::valid(&roles);
    let no_root_2 = FakeReleaseSource::serving(&[]);
    let fresh_root_2 = roles.root_envelope(2, ROOT_EXPIRES_AT, &[&roles]);
    let serving_fresh_root_2 = FakeReleaseSource::serving(&[("root/2.json", &fresh_root_2)]);

    let expired = [NOW - 1, NOW]
        .map(|expires_at| checked_from_root_expiring_at(&roles, expires_at, &no_root_2, &pair));
    let repaired = checked_from_root_expiring_at(&roles, NOW - 1, &serving_fresh_root_2, &pair);

    assert!(
        expired.iter().all(|outcome| matches!(
            outcome,
            Err(UpdaterError::Trust(TrustError::Expired(MetadataKind::Root)))
        )) && repaired.is_ok(),
        "expected Trust(Expired(Root)) for a root expired before and at the current time, and the \
         manifest accepted after a rotation to a fresh root, got {expired:?} and {repaired:?}"
    );
}
