// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The registry index of the valid chain (design.md "Formats", "Registry index"): version 12
//! pinning the publishers list by version and SHA-256 of its exact payload text and listing one
//! pack envelope with its id, version, SHA-256 and byte length; signed by the `registry` keys,
//! verified against the Nolishido root and the acquired publishers list and acquired through the
//! gate one second before it expires (G8).

use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext, AwsLcSha256,
    InMemorySeenVersions, MinimumVersions, TrustError, VerifiedRoot, verify_registry_index,
};
use serde_json::json;

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::LIST_VERSION;
use crate::sha256_hex::sha256_hex;
use crate::signed_envelope::{REGISTRY_INDEX_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::signing_key_set::SigningKeySet;
use crate::trusted_root::METADATA_EXPIRES_AT;

const INDEX_VERSION: u64 = 12;

/// The pack a registry index lists: its id and version, and its envelope, whose SHA-256 and byte
/// length the entry carries.
pub struct ListedPack<'a> {
    pub id: &'a str,
    pub version: u64,
    pub envelope: &'a str,
}

/// The payload text of the registry index pinning the publishers list of payload `list_text` and
/// listing `pack`.
pub fn registry_index_text(list_text: &str, pack: &ListedPack<'_>) -> String {
    json!({
        "version": INDEX_VERSION,
        "expires_at": METADATA_EXPIRES_AT,
        "publishers_list": {
            "version": LIST_VERSION,
            "sha256": sha256_hex(list_text.as_bytes()),
        },
        "packs": [{
            "id": pack.id,
            "version": pack.version,
            "sha256": sha256_hex(pack.envelope.as_bytes()),
            "size": pack.envelope.len(),
        }],
    })
    .to_string()
}

/// The registry index of payload `text`, signed by `signer`, verified against `root` and the
/// acquired `publishers_list` and acquired one second before it expires, with no version seen and
/// no embedded minimum.
pub fn acquired_index(
    signer: &SigningKeySet,
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
    text: &str,
) -> Result<AcquiredRegistryIndex, TrustError> {
    let envelope = signed_text_by(signer, REGISTRY_INDEX_PAYLOAD_TYPE, text);
    let verified = with_fake_algorithms(|algorithms| {
        verify_registry_index(
            envelope.as_bytes(),
            root,
            publishers_list,
            algorithms,
            &AwsLcSha256,
        )
    })?;
    let clock = FakeClock::at(METADATA_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context =
        AcquisitionContext::new(&clock, &no_version_seen, MinimumVersions::new(None, None));
    verified.acquire(root, &context)
}
