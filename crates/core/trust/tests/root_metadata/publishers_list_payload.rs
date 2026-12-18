// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A publishers list (design.md "Formats", "Publishers list") listing the publisher of a pack, signed
//! by a threshold of the `publishers` keys of a root, and its verification against a trusted root
//! with both fake algorithms.

use nolishido_trust::{
    AwsLcSha256, TrustError, VerifiedPublishersList, VerifiedRoot, verify_publishers_list,
};
use serde_json::{Map, Value, json};

use crate::root_payload::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, RootRole, THRESHOLD_ONE, signed_by, with_fake_algorithms,
};

const LIST_VERSION: u64 = 1;
const LIST_EXPIRES_AT: u64 = 1_893_456_000;

/// An envelope of publishers list version 1 listing publisher `acme` (one key, threshold 1, one
/// API host), signed with both algorithms by a threshold of the `publishers` keys.
pub fn publishers_list_signed_by(publishers: &RootRole) -> String {
    publishers_list_listing_acme(&RootRole::new(&[0xc1], THRESHOLD_ONE), publishers)
}

/// An envelope of publishers list version 1 listing publisher `acme` with the keys and threshold
/// of `acme` (one API host), signed with both algorithms by a threshold of the `publishers` keys.
pub fn publishers_list_listing_acme(acme: &RootRole, publishers: &RootRole) -> String {
    signed_by(
        &[publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        listing_acme(acme),
    )
}

/// Verifies `envelope` as a publishers list against `root` with both fake algorithms.
pub fn verify_list(
    envelope: &str,
    root: &VerifiedRoot,
) -> Result<VerifiedPublishersList, TrustError> {
    with_fake_algorithms(|algorithms| {
        verify_publishers_list(envelope.as_bytes(), root, algorithms, &AwsLcSha256)
    })
}

fn listing_acme(keys: &RootRole) -> Map<String, Value> {
    let mut acme = keys.listed();
    if let Value::Object(members) = &mut acme {
        members.insert("id".to_owned(), json!("acme"));
        members.insert("api_hosts".to_owned(), json!(["api.acme.example"]));
    }
    let mut members = Map::new();
    members.insert("version".to_owned(), json!(LIST_VERSION));
    members.insert("expires_at".to_owned(), json!(LIST_EXPIRES_AT));
    members.insert("publishers".to_owned(), json!([acme]));
    members
}
