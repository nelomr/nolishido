// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Load path refuses on its own" (G62): loading an installed pack through
//! `verify_pack`, with only the sample publisher's keys and no registry or publishers metadata,
//! applies the payload type, manifest format and total size checks that `install` masks behind
//! earlier stages (the publisher peek, its `JsonObject` probe and install step 1).

use nolishido_pack::{Oversize, PackError, VerifiedPack, verify_pack};
use nolishido_trust::{MalformedReason, PublisherId, RoleKeys, TrustError};
use serde_json::Value;

use crate::publishers_list_payload::{acquired_list, publishers_list_text, sample_publisher_keys};
use crate::sample_pack::{SAMPLE_PUBLISHER_ID, sample_manifest, signed_pack};
use crate::signed_envelope::{REGISTRY_INDEX_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::sized_pack::signed_pack_of_length;
use crate::trusted_root::NolishidoRoles;

/// 25 MiB: the pack total limit.
const PACK_LIMIT: usize = 26_214_400;

/// The members of the version-1 manifest in the order the strict format declares them, which is
/// the order a serde-derived struct reads the elements of a JSON sequence in.
const MANIFEST_MEMBER_ORDER: [&str; 15] = [
    "format_version",
    "id",
    "publisher",
    "version",
    "identity",
    "catalog",
    "api",
    "disclaimer",
    "theme",
    "companion",
    "blocks",
    "entity_kinds",
    "onboarding",
    "required_modules",
    "assets",
];

/// The sample publisher's keys as the valid chain's publishers list lists them.
fn listed_publisher_keys() -> Result<RoleKeys, TrustError> {
    let roles = NolishidoRoles::seeded();
    let trust_roots = roles.trust_roots()?;
    let list = acquired_list(
        &roles.publishers,
        trust_roots.primary().root(),
        &publishers_list_text(),
    )?;
    Ok(list
        .require_publisher(&PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned()))?
        .keys()
        .clone())
}

/// Loads `envelope` as an installed pack: `verify_pack` with `publisher_keys` and both fake
/// algorithms, nothing else.
fn load(envelope: &str, publisher_keys: &RoleKeys) -> Result<VerifiedPack, PackError> {
    with_fake_algorithms(|algorithms| verify_pack(envelope.as_bytes(), publisher_keys, algorithms))
}

#[test]
fn installed_pack_of_another_payload_type_is_refused_at_load() {
    // GIVEN a publisher-signed envelope whose payload type is not the pack payload type (its
    // payload is the valid sample manifest).
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let envelope = signed_text_by(
        &sample_publisher_keys(),
        REGISTRY_INDEX_PAYLOAD_TYPE,
        &Value::Object(manifest).to_string(),
    );

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let result = load(&envelope, &publisher_keys);

    // THEN it is refused as a wrong payload type.
    assert!(
        matches!(result, Err(PackError::Trust(TrustError::WrongPayloadType))),
        "expected Trust(WrongPayloadType), got {result:?}"
    );
}

#[test]
fn installed_pack_whose_manifest_is_a_json_array_is_refused_at_load() {
    // GIVEN a publisher-signed pack envelope whose payload is a JSON array: the sample manifest's
    // values in the order the strict format declares its members. A serde-derived struct also
    // accepts a JSON sequence, mapping its elements to the fields by position, so this array
    // carries a complete manifest and only the `JsonObject` wrapper refuses it (G62).
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let values: Vec<Value> = MANIFEST_MEMBER_ORDER
        .iter()
        .map(|member| manifest.get(*member).cloned().unwrap_or(Value::Null))
        .collect();
    let envelope = signed_pack(&Value::Array(values).to_string());

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let result = load(&envelope, &publisher_keys);

    // THEN it is refused as malformed.
    assert!(
        matches!(result, Err(PackError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}

#[test]
fn oversized_installed_pack_is_refused_at_load() {
    // GIVEN an envelope over 26_214_400 bytes (the signed sample pack, its assets within their
    // limit, padded to one byte over).
    let envelope =
        signed_pack_of_length(PACK_LIMIT + 1).expect("the sample manifest is a JSON object");
    assert_eq!(
        envelope.len(),
        PACK_LIMIT + 1,
        "the envelope is 25 MiB plus one byte"
    );

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let result = load(&envelope, &publisher_keys);

    // THEN it is refused as oversized before any parse.
    assert!(
        matches!(result, Err(PackError::Oversized(Oversize::Pack))),
        "expected Oversized(Pack), got {result:?}"
    );
}
