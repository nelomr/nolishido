// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Revoked pack refused" (G40): a pack whose requested id the acquired registry index
//! does not list is refused as revoked.

use nolishido_pack::PackError;
use nolishido_trust::InMemorySeenVersions;

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::registry_index_payload::ListedPack;
use crate::sample_pack::SAMPLE_PACK_VERSION;

#[test]
fn revoked_pack_is_refused() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    // The current registry index lists the envelope only under another pack id, not under the
    // sample pack id the install requests.
    let chain = AcquiredChain::listing(&ListedPack {
        id: "other-pack",
        version: SAMPLE_PACK_VERSION,
        envelope: &envelope,
    })
    .expect("the registry index lists only another pack");

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(result, Err(PackError::Revoked)),
        "expected Revoked, got {result:?}"
    );
}
