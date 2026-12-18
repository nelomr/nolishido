// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Packs of a third-party root are not reviewed by Nolishido" (G11), the scenario of the
//! Nolishido root as primary root: run with default features.

use nolishido_trust::{Review, RootKind, review};

use crate::pack_version::{api_hosts, modules};

#[test]
fn pack_of_the_nolishido_root_needs_no_acceptance() {
    let hosts = api_hosts(&["api.example.org"]);
    let required = modules(&["charts"]);

    let status = review(RootKind::Primary, None, &hosts, &required);

    assert_eq!(
        status,
        Review::Reviewed,
        "a pack of the Nolishido root is reviewed and needs no acceptance"
    );
}
