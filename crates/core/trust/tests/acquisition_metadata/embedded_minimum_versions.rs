// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Embedded minimum versions": the build's minimums reach the gate through
//! `MinimumVersions`; the trusted root and the publishers list expire one second after `now`
//! (design.md, G8).

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MetadataKind, MinimumVersions, TrustError,
    TrustRootId, Version,
};
use serde_json::json;

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{
    LIST_EXPIRES_AT, ListedPublisher, publishers_list_payload, verify_list,
};
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_by};
use crate::trusted_root::RootRoles;

#[test]
fn fresh_install_refuses_metadata_below_the_embedded_minimum() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let mut members = publishers_list_payload(&[ListedPublisher::acme()]);
    members.insert("version".to_owned(), json!(4));
    let envelope = signed_by(&[&roles.publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, members);
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &no_version_seen,
        TrustRootId::new("trusted-root".to_owned()),
        MinimumVersions::new(Some(Version::new(5)), None),
    );

    let result = list.acquire(&root, &context).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList), got {result:?}"
    );
}
