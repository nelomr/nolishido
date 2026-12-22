// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The publishers list of the valid chain: version 7
//! listing the sample publisher with its seeded keys and the sample API host, signed by the
//! `publishers` keys, verified against the Nolishido root and acquired through the gate one second
//! before it expires.

use nolishido_trust::{
    AcquiredPublishersList, AcquisitionContext, AwsLcSha256, InMemorySeenVersions, MinimumVersions,
    TrustError, VerifiedRoot, verify_publishers_list,
};
use serde_json::{Value, json};

use crate::fake_clock::FakeClock;
use crate::sample_pack::{SAMPLE_API_HOST, SAMPLE_PUBLISHER_ID};
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::trusted_root::METADATA_EXPIRES_AT;

/// The version of the publishers list, which the registry index pins.
pub const LIST_VERSION: u64 = 7;

/// The keys of the sample publisher: two keys, threshold 2.
pub fn sample_publisher_keys() -> SigningKeySet {
    SigningKeySet::new(&[0xa1, 0xa2], THRESHOLD_TWO)
}

/// The payload text of the publishers list listing only the sample publisher, whose allowed API
/// hosts are the sample API host.
pub fn publishers_list_text() -> String {
    publishers_list_text_of(SAMPLE_PUBLISHER_ID, SAMPLE_API_HOST)
}

/// The payload text of the publishers list listing only the publisher `id`, with the keys of the
/// sample publisher and `api_host` as its only allowed API host.
pub fn publishers_list_text_of(id: &str, api_host: &str) -> String {
    list_text_of(id, &sample_publisher_keys(), api_host)
}

/// The payload text of the publishers list listing only the sample publisher, with the keys and
/// threshold of `keys` and the sample API host.
pub fn publishers_list_text_with_keys(keys: &SigningKeySet) -> String {
    list_text_of(SAMPLE_PUBLISHER_ID, keys, SAMPLE_API_HOST)
}

/// The payload text of the publishers list listing only the publisher `id`, with the keys and
/// threshold of `keys` and `api_host` as its only allowed API host.
fn list_text_of(id: &str, keys: &SigningKeySet, api_host: &str) -> String {
    let mut publisher = keys.listed();
    publisher.insert("id".to_owned(), json!(id));
    publisher.insert("api_hosts".to_owned(), json!([api_host]));
    json!({
        "version": LIST_VERSION,
        "expires_at": METADATA_EXPIRES_AT,
        "publishers": [Value::Object(publisher)],
    })
    .to_string()
}

/// The publishers list of payload `text`, signed by `signer`, verified against `root` and acquired
/// one second before it expires, with no version seen and no embedded minimum.
pub fn acquired_list(
    signer: &SigningKeySet,
    root: &VerifiedRoot,
    text: &str,
) -> Result<AcquiredPublishersList, TrustError> {
    let envelope = signed_text_by(signer, PUBLISHERS_LIST_PAYLOAD_TYPE, text);
    let verified = with_fake_algorithms(|algorithms| {
        verify_publishers_list(envelope.as_bytes(), root, algorithms, &AwsLcSha256)
    })?;
    let clock = FakeClock::at(METADATA_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context =
        AcquisitionContext::new(&clock, &no_version_seen, MinimumVersions::new(None, None));
    verified.acquire(root, &context)
}
