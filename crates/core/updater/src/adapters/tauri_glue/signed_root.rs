// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Versions of one root, each delegating the six roles of a primary root to a key of its own and
//! signed by the `root` key; and versions of a root with another `root` key.

use serde_json::{Map, Value, json};

use super::fake_signing::{listed_role, signed_envelope};

const PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";

/// An expiry after every time the tests read.
const EXPIRES_AT: u64 = 1_893_456_000;

/// The byte that fills the public keys of the `root` role.
const ROOT_SEED: u8 = 0x11;
/// The byte that fills the public keys of the `root` role of another root.
const OTHER_ROOT_SEED: u8 = 0x12;
/// The byte that fills the public keys of the `release` role.
pub(super) const RELEASE_SEED: u8 = 0x41;
/// The byte that fills the public keys of the `timestamp` role.
pub(super) const TIMESTAMP_SEED: u8 = 0x56;

/// Each delegated role with the byte that fills its public keys.
const DELEGATED_ROLES: [(&str, u8); 5] = [
    ("publishers", 0x21),
    ("registry", 0x31),
    ("release", RELEASE_SEED),
    ("licence", 0x51),
    ("timestamp", TIMESTAMP_SEED),
];

/// The JSON bytes of the envelope of root `version`; every version has the same keys.
pub(super) fn root_envelope(version: u64) -> Vec<u8> {
    signed_root(ROOT_SEED, version, EXPIRES_AT)
}

/// As [`root_envelope`], expiring at `expires_at`.
pub(super) fn root_envelope_expiring_at(version: u64, expires_at: u64) -> Vec<u8> {
    signed_root(ROOT_SEED, version, expires_at)
}

/// As [`root_envelope`], with another `root` key, which alone signs it.
pub(super) fn root_envelope_of_another_key(version: u64) -> Vec<u8> {
    signed_root(OTHER_ROOT_SEED, version, EXPIRES_AT)
}

/// The JSON bytes of the envelope of root `version`, expiring at `expires_at`, whose `root` role
/// has the key of `root_seed`, which signs it.
fn signed_root(root_seed: u8, version: u64, expires_at: u64) -> Vec<u8> {
    let roles: Map<String, Value> = std::iter::once(("root", root_seed))
        .chain(DELEGATED_ROLES)
        .map(|(name, seed)| (name.to_owned(), listed_role(seed)))
        .collect();
    let payload = json!({ "version": version, "expires_at": expires_at, "roles": roles });
    signed_envelope(root_seed, PAYLOAD_TYPE, &payload)
        .to_string()
        .into_bytes()
}
