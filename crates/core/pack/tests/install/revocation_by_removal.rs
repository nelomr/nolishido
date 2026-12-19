// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Revocation by removal" (trust-chain), the pack half of "Pack of a removed publisher
//! is refused" (its lookup half is in the trust tests, 6.4): a pack signed by a publisher that the
//! acquired publishers list no longer holds is refused at install.

use nolishido_pack::PackError;
use nolishido_trust::{InMemorySeenVersions, TrustError};
use serde_json::{Value, json};

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::publishers_list_payload::LIST_VERSION;
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_API_HOST, SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::trusted_root::METADATA_EXPIRES_AT;

/// The payload text of the publishers list from which the sample publisher has been removed: it
/// lists only another publisher, of other keys.
fn list_text_without_the_sample_publisher() -> String {
    let mut other = SigningKeySet::new(&[0xb1, 0xb2], THRESHOLD_TWO).listed();
    other.insert("id".to_owned(), json!("other-publisher"));
    other.insert("api_hosts".to_owned(), json!([SAMPLE_API_HOST]));
    json!({
        "version": LIST_VERSION,
        "expires_at": METADATA_EXPIRES_AT,
        "publishers": [Value::Object(other)],
    })
    .to_string()
}

#[test]
fn pack_of_a_removed_publisher_is_refused() {
    // Signed by the sample publisher, whom the manifest names.
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope: &envelope,
    };
    let chain = AcquiredChain::nolishido(&list_text_without_the_sample_publisher(), |list_text| {
        registry_index_text(list_text, &pack)
    })
    .expect("the registry index pins the list without the sample publisher and lists the pack");

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(
            result,
            Err(PackError::Trust(TrustError::PublisherNotListed))
        ),
        "expected Trust(PublisherNotListed), got {result:?}"
    );
}
