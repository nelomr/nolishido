// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Update offer matches the verified manifest".

use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

/// A well-formed url other than the `darwin-aarch64` target's.
const ANOTHER_URL: &str = "https://releases.example.test/app/0.4.0/app-another.app.tar.gz";

#[test]
fn update_entry_pointing_at_another_url_installs_nothing() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::valid(&roles);
    let check = UpdateCheck {
        offered_url: ANOTHER_URL.to_owned(),
        ..UpdateCheck::of(&pair)
    };

    let result = check.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::UrlMismatch)),
        "expected UrlMismatch, got {result:?}"
    );
}

#[test]
fn update_entry_with_another_version_installs_nothing() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::of_version(&roles, "0.5.0");
    let check = UpdateCheck {
        offered_version: "0.6.0".to_owned(),
        ..UpdateCheck::of(&pair)
    };

    let result = check.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::VersionMismatch)),
        "expected VersionMismatch, got {result:?}"
    );
}
