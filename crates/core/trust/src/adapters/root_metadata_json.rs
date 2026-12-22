// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root metadata JSON wire format, mapped to domain types (anti-corruption layer).

use std::collections::HashMap;
use std::num::NonZeroU32;

use serde::{Deserialize, Deserializer};

use super::envelope_json::decode_base64;
use super::json_object::JsonObject;
use crate::domain::{
    KeyId, MalformedReason, Role, RoleKey, RoleKeys, Timestamp, TrustError, UnverifiedRoot, Version,
};
use crate::ports::Digest;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootMetadataDto {
    version: u64,
    expires_at: u64,
    #[serde(default, deserialize_with = "present")]
    registry_url: Option<String>,
    roles: JsonObject<RolesDto>,
}

/// One named field per role, so a repeated role name is refused as a duplicate field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RolesDto {
    root: JsonObject<RoleDto>,
    #[serde(default, deserialize_with = "present")]
    publishers: Option<JsonObject<RoleDto>>,
    #[serde(default, deserialize_with = "present")]
    registry: Option<JsonObject<RoleDto>>,
    #[serde(default, deserialize_with = "present")]
    release: Option<JsonObject<RoleDto>>,
    #[serde(default, deserialize_with = "present")]
    licence: Option<JsonObject<RoleDto>>,
    #[serde(default, deserialize_with = "present")]
    timestamp: Option<JsonObject<RoleDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleDto {
    keys: Vec<JsonObject<KeyDto>>,
    threshold: NonZeroU32,
}

/// One key of a role or of a publisher.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct KeyDto {
    keyid: String,
    ed25519: String,
    ml_dsa_65: String,
}

/// Parses the root metadata `payload` and decodes its public keys strictly.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when the payload is not JSON or does
/// not match the root metadata format, and with [`MalformedReason::Base64`] when a public key is
/// not strict base64; [`TrustError::KeyIdMismatch`] when a key declares another key id than the
/// one computed from its public keys through `digest`, [`TrustError::DigestUnavailable`] when
/// `digest` cannot compute a key id, and [`TrustError::RoleThresholdUnreachable`] when a role
/// lists fewer distinct key ids than its threshold.
pub(crate) fn parse_root_metadata(
    payload: &[u8],
    digest: &dyn Digest,
) -> Result<UnverifiedRoot, TrustError> {
    let JsonObject(RootMetadataDto {
        version,
        expires_at,
        registry_url,
        roles,
    }) = serde_json::from_slice::<JsonObject<RootMetadataDto>>(payload)
        .map_err(|_| TrustError::Malformed(MalformedReason::Shape))?;
    let JsonObject(RolesDto {
        root,
        publishers,
        registry,
        release,
        licence,
        timestamp,
    }) = roles;
    let delegated = [
        (Role::Publishers, publishers),
        (Role::Registry, registry),
        (Role::Release, release),
        (Role::Licence, licence),
        (Role::Timestamp, timestamp),
    ]
    .into_iter()
    .filter_map(|(role, listed)| listed.map(|listed| Ok((role, role_keys(listed)?))))
    .collect::<Result<HashMap<_, _>, TrustError>>()?;
    UnverifiedRoot::new(
        Version::new(version),
        Timestamp::new(expires_at),
        role_keys(root)?,
        delegated,
        digest,
    )
    .map(|root| root.with_registry_url(registry_url))
}

fn role_keys(JsonObject(dto): JsonObject<RoleDto>) -> Result<RoleKeys, TrustError> {
    listed_role_keys(dto.keys, dto.threshold)
}

/// The listed `keys` with `threshold`, the shape shared by a role and a publisher; the public keys
/// are decoded strictly.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Base64`] when a public key is not strict
/// base64.
pub(super) fn listed_role_keys(
    keys: Vec<JsonObject<KeyDto>>,
    threshold: NonZeroU32,
) -> Result<RoleKeys, TrustError> {
    let keys = keys.into_iter().map(role_key).collect::<Result<_, _>>()?;
    Ok(RoleKeys::new(keys, threshold))
}

fn role_key(JsonObject(dto): JsonObject<KeyDto>) -> Result<RoleKey, TrustError> {
    Ok(RoleKey::new(
        KeyId::new(dto.keyid),
        decode_base64(&dto.ed25519)?,
        decode_base64(&dto.ml_dsa_65)?,
    ))
}

/// The value of an optional member that is there: `null` is refused as any other value of another
/// type, where `Option` alone reads it as a member left out.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
