// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Target of the running platform".

use nolishido_updater::UpdaterError;

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, with_target};
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

const DARWIN_X86_64_URL: &str = "https://releases.example.test/app/0.4.0/app-x86_64.app.tar.gz";

#[test]
fn manifest_without_the_running_target_offers_nothing() {
    let roles = NolishidoRoles::seeded();
    let darwin_only = with_target(manifest(), "darwin-x86_64", DARWIN_X86_64_URL);
    let pair = ReleasePair::bound(&roles, darwin_only);
    let check = UpdateCheck {
        running_target: "windows-x86_64".to_owned(),
        ..UpdateCheck::of(&pair)
    };

    let result = check.verified_at(&roles, NOW);

    assert!(
        matches!(result, Err(UpdaterError::TargetMissing)),
        "expected TargetMissing, got {result:?}"
    );
}
