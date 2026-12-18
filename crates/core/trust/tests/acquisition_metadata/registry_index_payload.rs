// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Registry index payloads (design.md "Formats", "Registry index"): version 12 pinning a chosen
//! publishers list version and hash and listing chosen packs; the publishers list version 7 they
//! pin, as a fixed payload text with a known-answer SHA-256, acquired through the gate (R12); and
//! their verification against a trusted root and that acquired list, with both fake algorithms and
//! the real `AwsLcSha256` or a chosen `Digest`.

use nolishido_trust::{
    AcquiredPublishersList, AwsLcSha256, Digest, PackId, TrustError, VerifiedRegistryIndex,
    VerifiedRoot, Version, verify_registry_index,
};
use serde_json::{Map, Value, json};

use crate::publishers_list_payload::acquired_list;
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::trusted_root::RootRoles;

const INDEX_VERSION: u64 = 12;
const INDEX_EXPIRES_AT: u64 = 1_893_456_000;

/// The exact payload text of the pinned publishers list, version 7. Its spaces, which
/// `serde_json` never writes, make a digest over re-serialized members differ from one over these
/// exact bytes.
const PINNED_LIST_PAYLOAD: &str = r#"{"version": 7, "expires_at": 1893456000, "publishers": []}"#;

/// The version of `PINNED_LIST_PAYLOAD`.
pub const PINNED_LIST_VERSION: u64 = 7;

/// SHA-256 of `PINNED_LIST_PAYLOAD`, computed outside the crate under test (`shasum -a 256` and
/// `openssl dgst -sha256` agree).
pub const PINNED_LIST_SHA256: &str =
    "3f72e8b4af3e3a22dce345d64141e02428e2718c6e2b666971b999fd50dad88a";

/// One pack of the registry index; its SHA-256 is 32 bytes of `sha256_byte`.
pub struct ListedPack {
    id: &'static str,
    version: u64,
    sha256_byte: u8,
    size: u64,
}

impl ListedPack {
    pub fn new(id: &'static str, version: u64, sha256_byte: u8, size: u64) -> Self {
        Self {
            id,
            version,
            sha256_byte,
            size,
        }
    }

    pub fn id(&self) -> PackId {
        PackId::new(self.id.to_owned())
    }

    pub fn version(&self) -> Version {
        Version::new(self.version)
    }

    pub fn sha256(&self) -> [u8; 32] {
        [self.sha256_byte; 32]
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    fn listed(&self) -> Value {
        json!({
            "id": self.id,
            "version": self.version,
            "sha256": format!("{:02x}", self.sha256_byte).repeat(32),
            "size": self.size,
        })
    }
}

/// The members of registry index version 12 pinning publishers list `pin_version` with hash
/// `pin_sha256` (lowercase hex) and listing `packs`, in order.
pub fn registry_index_payload(
    pin_version: u64,
    pin_sha256: &str,
    packs: &[ListedPack],
) -> Map<String, Value> {
    let listed: Vec<Value> = packs.iter().map(ListedPack::listed).collect();
    let mut members = Map::new();
    members.insert("version".to_owned(), json!(INDEX_VERSION));
    members.insert("expires_at".to_owned(), json!(INDEX_EXPIRES_AT));
    members.insert(
        "publishers_list".to_owned(),
        json!({ "version": pin_version, "sha256": pin_sha256 }),
    );
    members.insert("packs".to_owned(), json!(listed));
    members
}

/// The pinned publishers list, signed by a threshold of the `publishers` keys of `roles`,
/// verified against `root` and acquired through the gate (G8).
pub fn pinned_publishers_list(
    roles: &RootRoles,
    root: &VerifiedRoot,
) -> Result<AcquiredPublishersList, TrustError> {
    let envelope = signed_text_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        PINNED_LIST_PAYLOAD,
    );
    acquired_list(&envelope, root)
}

/// Verifies `envelope` as a registry index against `root` and the acquired `publishers_list`,
/// with both fake algorithms and the real SHA-256.
pub fn verify_index(
    envelope: &str,
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
) -> Result<VerifiedRegistryIndex, TrustError> {
    verify_index_digesting_with(envelope, root, publishers_list, &AwsLcSha256)
}

/// Verifies `envelope` as a registry index against `root` and the acquired `publishers_list`,
/// with both fake algorithms and `digest` for the pin.
pub fn verify_index_digesting_with(
    envelope: &str,
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
    digest: &dyn Digest,
) -> Result<VerifiedRegistryIndex, TrustError> {
    with_fake_algorithms(|algorithms| {
        verify_registry_index(
            envelope.as_bytes(),
            root,
            publishers_list,
            algorithms,
            digest,
        )
    })
}
