// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The load of an installed pack: what the app records of it, the record of the sample pack, the keys
//! of the sample publisher, and `verify_pack` with both fake algorithms. Every load of these tests goes
//! through here.

use std::collections::BTreeSet;

use nolishido_pack::{LoadRequest, PackError, VerifiedPack, verify_pack};
use nolishido_trust::{
    AwsLcSha256, Digest, ModuleId, PackId, PublisherId, RoleKeys, TrustError, Version,
};

use crate::publishers_list_payload::{
    acquired_list, publishers_list_text_with_keys, sample_publisher_keys,
};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, SAMPLE_PACK_VERSION, SAMPLE_PUBLISHER_ID};
use crate::signed_envelope::with_fake_algorithms;
use crate::signing_key_set::SigningKeySet;
use crate::trusted_root::NolishidoRoles;

/// What the app records of an installed pack and gives back to load it.
pub struct PackRecord {
    pub id: &'static str,
    pub version: u64,
    pub sha256: [u8; 32],
}

/// The record of the sample pack: its id, version 1 and the real SHA-256 of `envelope`.
pub fn sample_record(envelope: &str) -> Result<PackRecord, TrustError> {
    let sha256 = AwsLcSha256
        .sha256(envelope.as_bytes())
        .map_err(|_| TrustError::DigestUnavailable)?;
    Ok(PackRecord {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        sha256,
    })
}

/// The sample publisher's keys as the valid chain's publishers list lists them.
pub fn listed_publisher_keys() -> Result<RoleKeys, TrustError> {
    publisher_keys_listed_as(&sample_publisher_keys())
}

/// The sample publisher's keys as a publishers list gives them when it lists `keys` and their threshold.
pub fn publisher_keys_listed_as(keys: &SigningKeySet) -> Result<RoleKeys, TrustError> {
    let roles = NolishidoRoles::seeded();
    let trust_roots = roles.trust_roots()?;
    let list = acquired_list(
        &roles.publishers,
        trust_roots.primary().root(),
        &publishers_list_text_with_keys(keys),
    )?;
    let publisher = list.require_publisher(&PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned()))?;
    Ok(publisher.keys().clone())
}

/// The request to load `envelope` as the installed pack of `record` with the publisher's `keys`, given no
/// built-in modules.
pub fn load_request<'a>(
    record: &PackRecord,
    envelope: &'a str,
    keys: &'a RoleKeys,
) -> LoadRequest<'a> {
    LoadRequest::new(
        PackId::new(record.id.to_owned()),
        Version::new(record.version),
        record.sha256,
        envelope.as_bytes(),
        keys,
    )
}

/// Loads `envelope` as the installed pack of `record`: `verify_pack` with the publisher's `keys`, the
/// sample module built in, `digest` and both fake algorithms, nothing else.
pub fn load(
    record: &PackRecord,
    envelope: &str,
    keys: &RoleKeys,
    digest: &dyn Digest,
) -> Result<VerifiedPack, PackError> {
    let built_in_modules = BTreeSet::from([ModuleId::new(SAMPLE_MODULE.to_owned())]);
    let request = load_request(record, envelope, keys).with_built_in_modules(&built_in_modules);
    with_fake_algorithms(|algorithms| verify_pack(&request, digest, algorithms))
}

/// The code of the refusal when `envelope` is loaded as an installed pack, with its own record; `Ok` when
/// it is accepted. The outer error is a fixture failure.
pub fn loaded(envelope: &str) -> Result<Result<(), String>, TrustError> {
    let keys = listed_publisher_keys()?;
    let result = load(&sample_record(envelope)?, envelope, &keys, &AwsLcSha256);
    Ok(result.map(|_| ()).map_err(|error| error.code()))
}
