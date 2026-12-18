// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Publishers list payloads (design.md "Formats", "Publishers list"): version 7 listing chosen
//! publishers, each with seeded signing keys, a threshold and allowed API hosts; their
//! verification against a trusted root with both fake algorithms; and their acquisition through
//! the gate one second before the trusted root and the list expire (G8).

use std::num::NonZeroU32;

use nolishido_trust::{
    AcquiredPublishersList, AcquisitionContext, ApiHost, AwsLcSha256, InMemorySeenVersions,
    MinimumVersions, PublisherId, RoleKeys, TrustError, VerifiedPublishersList, VerifiedRoot,
    verify_publishers_list,
};
use serde_json::{Map, Value, json};

use crate::fake_clock::FakeClock;
use crate::signed_envelope::with_fake_algorithms;
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};

const LIST_VERSION: u64 = 7;
/// The `expires_at` of the publishers list payloads.
pub const LIST_EXPIRES_AT: u64 = 1_893_456_000;

/// One publisher of the publishers list.
pub struct ListedPublisher {
    id: &'static str,
    keys: SigningKeySet,
    api_hosts: Vec<&'static str>,
}

impl ListedPublisher {
    /// Publisher `id` with one key per seed, `threshold` and `api_hosts`.
    pub fn new(
        id: &'static str,
        seeds: &[u8],
        threshold: NonZeroU32,
        api_hosts: &[&'static str],
    ) -> Self {
        Self::with_keys(id, SigningKeySet::new(seeds, threshold), api_hosts)
    }

    /// Publisher `id` with `keys` and `api_hosts`.
    pub fn with_keys(id: &'static str, keys: SigningKeySet, api_hosts: &[&'static str]) -> Self {
        Self {
            id,
            keys,
            api_hosts: api_hosts.to_vec(),
        }
    }

    /// `acme`: two keys, threshold 2, one API host.
    pub fn acme() -> Self {
        Self::new("acme", &[0xa1, 0xa2], THRESHOLD_TWO, &["api.acme.example"])
    }

    /// `globex`: one key, threshold 1, two API hosts.
    pub fn globex() -> Self {
        Self::new(
            "globex",
            &[0xb1],
            THRESHOLD_ONE,
            &["data.globex.example", "status.globex.example"],
        )
    }

    pub fn id(&self) -> PublisherId {
        PublisherId::new(self.id.to_owned())
    }

    /// The keys and threshold this publisher lists, as the verifier is expected to return them.
    pub fn role_keys(&self) -> RoleKeys {
        self.keys.role_keys()
    }

    /// The API hosts this publisher lists, as the verifier is expected to return them.
    pub fn api_hosts(&self) -> Vec<ApiHost> {
        self.api_hosts
            .iter()
            .map(|host| ApiHost::new((*host).to_owned()))
            .collect()
    }

    fn listed(&self) -> Value {
        let (keys, threshold) = self.keys.listed();
        json!({
            "id": self.id,
            "keys": keys,
            "threshold": threshold,
            "api_hosts": self.api_hosts,
        })
    }
}

/// The members of publishers list version 7 listing `publishers`, in order.
pub fn publishers_list_payload(publishers: &[ListedPublisher]) -> Map<String, Value> {
    let listed: Vec<Value> = publishers.iter().map(ListedPublisher::listed).collect();
    let mut members = Map::new();
    members.insert("version".to_owned(), json!(LIST_VERSION));
    members.insert("expires_at".to_owned(), json!(LIST_EXPIRES_AT));
    members.insert("publishers".to_owned(), json!(listed));
    members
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

/// Verifies `envelope` as a publishers list against `root` and acquires it through the gate one
/// second before the trusted root and the list expire (both at `LIST_EXPIRES_AT`), with no version
/// seen and no embedded minimum (G8).
pub fn acquired_list(
    envelope: &str,
    root: &VerifiedRoot,
) -> Result<AcquiredPublishersList, TrustError> {
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context =
        AcquisitionContext::new(&clock, &no_version_seen, MinimumVersions::new(None, None));
    verify_list(envelope, root)?.acquire(root, &context)
}
