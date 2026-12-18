// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Packs of a third-party root are not reviewed by Nolishido" (G11), the scenarios of a
//! pack trusted through a third-party root. Version 1 calls `api.example.org` and requires `charts`;
//! the user's accepted record holds exactly those.

// The scenarios are a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Acceptance, AcceptedPack, Review, RootKind, review};

use crate::pack_version::{api_hosts, modules};

const VERSION_1_HOSTS: &[&str] = &["api.example.org"];
const VERSION_1_MODULES: &[&str] = &["charts"];

fn accepted_version_1() -> AcceptedPack {
    AcceptedPack::new(api_hosts(VERSION_1_HOSTS), modules(VERSION_1_MODULES))
}

#[test]
fn first_install_through_a_third_party_root_needs_acceptance() {
    let hosts = api_hosts(VERSION_1_HOSTS);
    let required = modules(VERSION_1_MODULES);

    let status = review(RootKind::ThirdParty, None, &hosts, &required);

    assert_eq!(
        status,
        Review::NotReviewed {
            acceptance: Acceptance::Required
        },
        "a first install through a third-party root is not reviewed and needs acceptance"
    );
}

#[test]
fn new_version_adding_an_api_host_needs_acceptance_again() {
    let accepted = accepted_version_1();
    let version_2_hosts = api_hosts(&["api.example.org", "data.example.org"]);
    let version_2_modules = modules(VERSION_1_MODULES);

    let status = review(
        RootKind::ThirdParty,
        Some(&accepted),
        &version_2_hosts,
        &version_2_modules,
    );

    assert_eq!(
        status,
        Review::NotReviewed {
            acceptance: Acceptance::Required
        },
        "a version adding an API host is not reviewed and needs acceptance again"
    );
}

#[test]
fn new_version_adding_a_required_module_needs_acceptance_again() {
    let accepted = accepted_version_1();
    let version_2_hosts = api_hosts(VERSION_1_HOSTS);
    let version_2_modules = modules(&["alerts", "charts"]);

    let status = review(
        RootKind::ThirdParty,
        Some(&accepted),
        &version_2_hosts,
        &version_2_modules,
    );

    assert_eq!(
        status,
        Review::NotReviewed {
            acceptance: Acceptance::Required
        },
        "a version adding a required module is not reviewed and needs acceptance again"
    );
}

#[test]
fn new_version_without_new_hosts_or_modules_needs_no_new_acceptance() {
    let accepted = accepted_version_1();
    let version_2_hosts = api_hosts(VERSION_1_HOSTS);
    let version_2_modules = modules(VERSION_1_MODULES);

    let status = review(
        RootKind::ThirdParty,
        Some(&accepted),
        &version_2_hosts,
        &version_2_modules,
    );

    assert_eq!(
        status,
        Review::NotReviewed {
            acceptance: Acceptance::NotRequired
        },
        "a version with the same API hosts and required modules is not reviewed and needs no new acceptance"
    );
}
