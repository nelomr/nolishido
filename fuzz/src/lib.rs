// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The test doubles and fixed values of the fuzz targets: accept-all signatures, a last-byte digest,
//! a fixed clock, two test keys, the envelope wrapper, and the trusted root and publishers list built
//! from their seeds.

use std::num::NonZeroU32;
use std::sync::LazyLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AcquiredPublishersList, AcquisitionContext, AlgorithmId, Clock, Digest, DigestUnavailable,
    InMemorySeenVersions, KeyId, MinimumVersions, RoleKey, RoleKeys, SignatureAlgorithm, Timestamp,
    VerifiedRoot, verify_publishers_list, verify_root,
};

/// The id of the first test key: the last byte of its ML-DSA-65 key repeated 32 times, in hex.
const KEY_ID: &str = "2121212121212121212121212121212121212121212121212121212121212121";

/// The id of the second test key, made as the first one.
const SECOND_KEY_ID: &str = "2222222222222222222222222222222222222222222222222222222222222222";

/// Each test key as its id and the byte its public keys repeat.
const TEST_KEYS: [(&str, u8); 2] = [(KEY_ID, 0x21), (SECOND_KEY_ID, 0x22)];

/// The fixed clock's time, before every `expires_at` of the seeds.
const NOW: u64 = 1_800_000_000;

/// The payload type of root metadata.
pub const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";

/// The payload type of a publishers list.
pub const PUBLISHERS_LIST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.publishers-list+json";

/// The payload type of a registry index.
pub const REGISTRY_INDEX_PAYLOAD_TYPE: &str = "application/vnd.nolishido.registry-index+json";

/// The payload type of a pack.
pub const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";

/// Accepts every signature of its algorithm, so the input reaches what is behind the check.
struct AcceptAll(AlgorithmId);

impl SignatureAlgorithm for AcceptAll {
    fn id(&self) -> AlgorithmId {
        self.0
    }

    fn verify(&self, _public_key: &[u8], _message: &[u8], _signature: &[u8]) -> bool {
        true
    }
}

/// Runs `verification` with both accept-all algorithms.
pub fn with_accept_all<T>(verification: impl FnOnce(&[&dyn SignatureAlgorithm]) -> T) -> T {
    verification(&[
        &AcceptAll(AlgorithmId::Ed25519),
        &AcceptAll(AlgorithmId::MlDsa65),
    ])
}

/// A role of both test keys, threshold two.
#[must_use]
pub fn test_role() -> RoleKeys {
    let keys = TEST_KEYS
        .map(|(id, byte)| RoleKey::new(KeyId::new(id.to_owned()), vec![byte; 32], vec![byte; 1952]))
        .into();
    RoleKeys::new(keys, NonZeroU32::MIN.saturating_add(1))
}

/// An envelope of `payload_type` around `payload`, with an entry of each algorithm of both test keys.
#[must_use]
pub fn wrapped(payload_type: &str, payload: &[u8]) -> Vec<u8> {
    let payload = STANDARD.encode(payload);
    let signatures = TEST_KEYS
        .map(|(id, _)| {
            format!(
                r#"{{"alg":"ed25519","keyid":"{id}","sig":""}},{{"alg":"ml-dsa-65","keyid":"{id}","sig":""}}"#
            )
        })
        .join(",");
    format!(
        r#"{{"payloadType":"{payload_type}","payload":"{payload}","signatures":[{signatures}]}}"#
    )
    .into_bytes()
}

/// Gives the last byte of the data repeated 32 times, and zeros for empty data: a key id can equal
/// its hash, and keys with other last bytes have other ids.
pub struct LastByteDigest;

impl Digest for LastByteDigest {
    fn sha256(&self, data: &[u8]) -> Result<[u8; 32], DigestUnavailable> {
        Ok([data.last().copied().unwrap_or_default(); 32])
    }
}

/// Ends the process, naming the seed of `target` that `accepts` refuses: a target that no longer
/// reaches its parser must not pass in silence.
pub fn require_accepted_seeds(
    target: &str,
    seeds: &[(&str, &[u8])],
    accepts: impl Fn(&[u8]) -> bool,
) {
    for (name, seed) in seeds {
        if !accepts(seed) {
            eprintln!("{target}: the {name} seed is refused");
            std::process::abort();
        }
    }
}

/// Always tells the same time.
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::new(NOW)
    }
}

/// The envelope of the root metadata seed.
#[must_use]
pub fn root_envelope() -> Vec<u8> {
    wrapped(
        ROOT_PAYLOAD_TYPE,
        include_bytes!("../seeds/root_metadata/valid"),
    )
}

/// The verified root of the root metadata seed, built once; ends the process when it is refused.
#[must_use]
pub fn trusted_root() -> &'static VerifiedRoot {
    static ROOT: LazyLock<VerifiedRoot> = LazyLock::new(|| {
        let verified = with_accept_all(|algorithms| {
            verify_root(&root_envelope(), algorithms, &LastByteDigest)
        });
        let Ok(root) = verified else {
            eprintln!("the root seed is refused");
            std::process::abort();
        };
        root
    });
    &ROOT
}

/// The acquired list of the publishers list seed, built once; ends the process when it is refused.
#[must_use]
pub fn publishers_list() -> &'static AcquiredPublishersList {
    static LIST: LazyLock<AcquiredPublishersList> = LazyLock::new(|| {
        let envelope = wrapped(
            PUBLISHERS_LIST_PAYLOAD_TYPE,
            include_bytes!("../seeds/publishers_list/valid"),
        );
        let acquired = with_accept_all(|algorithms| {
            verify_publishers_list(&envelope, trusted_root(), algorithms, &LastByteDigest)
        })
        .and_then(|list| {
            let seen_versions = InMemorySeenVersions::default();
            let context = AcquisitionContext::new(
                &FixedClock,
                &seen_versions,
                MinimumVersions::new(None, None),
            );
            list.acquire(trusted_root(), &context)
        });
        let Ok(list) = acquired else {
            eprintln!("the publishers list seed is refused");
            std::process::abort();
        };
        list
    });
    &LIST
}
