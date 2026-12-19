// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Verification against a list of trust roots" (trust-roots), the pack half of
//! "Verifier given only the Nolishido root refuses packs of another root" (G45, R17; the
//! publishers list half is in the trust tests, 7.4): a pack signed and listed under metadata
//! acquired against another trust root is refused when the list of trust roots holds only the
//! Nolishido root.

use nolishido_pack::PackError;
use nolishido_trust::{InMemorySeenVersions, TrustError};

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::other_root::OtherRootRoles;
use crate::publishers_list_payload::{acquired_list, publishers_list_text};
use crate::registry_index_payload::{ListedPack, acquired_index, registry_index_text};
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::trusted_root::NolishidoRoles;

#[test]
fn verifier_given_only_the_nolishido_root_refuses_packs_of_another_root() {
    let trust_roots = NolishidoRoles::seeded()
        .trust_roots()
        .expect("the Nolishido root is the primary root of the list");
    let other = OtherRootRoles::seeded();
    let other_root = other
        .verified()
        .expect("the other trust root's metadata is correctly signed");
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    // The pack's publishers list and registry index, acquired against the other trust root.
    let list_text = publishers_list_text();
    let publishers_list = acquired_list(&other.publishers, &other_root, &list_text)
        .expect("the publishers list is acquired under the other trust root");
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope: &envelope,
    };
    let registry_index = acquired_index(
        &other.registry,
        &other_root,
        &publishers_list,
        &registry_index_text(&list_text, &pack),
    )
    .expect("the registry index is acquired under the other trust root");
    let chain = AcquiredChain::new(trust_roots, publishers_list, registry_index);

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(
            result,
            Err(PackError::Trust(TrustError::TrustRootNotListed))
        ),
        "expected Trust(TrustRootNotListed), got {result:?}"
    );
}
