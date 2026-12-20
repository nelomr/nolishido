// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Version floor".

use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

#[test]
fn rolled_back_manifest_is_refused() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::valid(&roles);
    // The running version is newer than the manifest's `0.4.0`, or one that does not parse or
    // carries a pre-release suffix, each older than `0.4.0` once read leniently.
    let running_versions = [
        ("running 0.5.0", "0.5.0"),
        ("running version that does not parse", "0.3"),
        ("running pre-release version", "0.3.0-beta.1"),
    ];

    let not_refused: Vec<_> = running_versions
        .into_iter()
        .map(|(form, running_version)| {
            let check = UpdateCheck {
                running_version: running_version.to_owned(),
                ..UpdateCheck::of(&pair)
            };
            (form, check.verified_at(&roles, NOW))
        })
        .filter(|(_, result)| !matches!(result, Err(UpdaterError::NotNewer)))
        .collect();

    assert!(
        not_refused.is_empty(),
        "expected NotNewer for every form, got {not_refused:?}"
    );
}

#[test]
fn same_version_is_not_offered() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::of_version(&roles, "0.5.0");
    let check = UpdateCheck {
        offered_version: "0.5.0".to_owned(),
        running_version: "0.5.0".to_owned(),
        ..UpdateCheck::of(&pair)
    };

    let result = check.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::NotNewer)),
        "expected NotNewer, got {result:?}"
    );
}
