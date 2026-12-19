// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Packs of a third-party root are not reviewed by Nolishido" (trust-roots), its
//! install scenario "Pack installed through a third-party root needs acceptance" (G49): the review
//! of trust's review policy is carried by the installed pack. The pure policy scenarios are in the
//! trust tests (7.10).

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Acceptance, AwsLcSha256, InMemorySeenVersions, Review, RootKind};

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::other_root::OtherRootRoles;
use crate::publishers_list_payload::{acquired_list, publishers_list_text};
use crate::registry_index_payload::{ListedPack, acquired_index, registry_index_text};
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;

#[test]
fn pack_installed_through_a_third_party_root_needs_acceptance() {
    let mut trust_roots = NolishidoRoles::seeded()
        .trust_roots()
        .expect("the Nolishido root is the primary root of the list");
    let third_party = OtherRootRoles::seeded();
    let fingerprint = third_party
        .verified()
        .expect("the third-party root metadata is correctly signed")
        .id()
        .clone();
    with_fake_algorithms(|algorithms| {
        trust_roots
            .import(
                third_party.envelope().as_bytes(),
                &fingerprint,
                algorithms,
                &AwsLcSha256,
            )
            .map(|_| ())
    })
    .expect("the third-party root is imported with its fingerprint");
    let imported = trust_roots
        .roots()
        .find(|root| root.kind() == RootKind::ThirdParty)
        .expect("the list of trust roots holds the imported root")
        .root();
    // The pack's publishers list and registry index, acquired against the imported root.
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let list_text = publishers_list_text();
    let publishers_list = acquired_list(&third_party.publishers, imported, &list_text)
        .expect("the publishers list is acquired under the third-party root");
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope: &envelope,
    };
    let registry_index = acquired_index(
        &third_party.registry,
        imported,
        &publishers_list,
        &registry_index_text(&list_text, &pack),
    )
    .expect("the registry index is acquired under the third-party root");
    let chain = AcquiredChain::new(trust_roots, publishers_list, registry_index);

    // No accepted record is given with the install.
    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    let not_reviewed = Review::NotReviewed {
        acceptance: Acceptance::Required,
    };
    assert!(
        matches!(&result, Ok(installed) if installed.review() == not_reviewed),
        "expected the install accepted, not reviewed and requiring acceptance, got {result:?}"
    );
}
