// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root metadata JSON wire format, mapped to domain types (anti-corruption layer).

use std::collections::HashMap;
use std::num::NonZeroU32;

use serde::Deserialize;

use super::envelope_json::decode_base64;
use crate::domain::{
    KeyId, MalformedReason, Role, RoleKey, RoleKeys, Timestamp, TrustError, UnverifiedRoot, Version,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootMetadataDto {
    version: u64,
    expires_at: u64,
    roles: RolesDto,
}

/// One named field per role, so a repeated role name is refused as a duplicate field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RolesDto {
    root: RoleDto,
    publishers: Option<RoleDto>,
    registry: Option<RoleDto>,
    release: Option<RoleDto>,
    licence: Option<RoleDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleDto {
    keys: Vec<KeyDto>,
    threshold: NonZeroU32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyDto {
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
/// not strict base64; [`TrustError::RoleThresholdUnreachable`] when a role lists fewer distinct
/// key ids than its threshold.
pub(crate) fn parse_root_metadata(payload: &[u8]) -> Result<UnverifiedRoot, TrustError> {
    let dto: RootMetadataDto = serde_json::from_slice(payload)
        .map_err(|_| TrustError::Malformed(MalformedReason::Shape))?;
    let RolesDto {
        root,
        publishers,
        registry,
        release,
        licence,
    } = dto.roles;
    let delegated = [
        (Role::Publishers, publishers),
        (Role::Registry, registry),
        (Role::Release, release),
        (Role::Licence, licence),
    ]
    .into_iter()
    .filter_map(|(role, listed)| listed.map(|listed| Ok((role, role_keys(listed)?))))
    .collect::<Result<HashMap<_, _>, TrustError>>()?;
    UnverifiedRoot::new(
        Version::new(dto.version),
        Timestamp::new(dto.expires_at),
        role_keys(root)?,
        delegated,
    )
}

fn role_keys(dto: RoleDto) -> Result<RoleKeys, TrustError> {
    let keys = dto
        .keys
        .into_iter()
        .map(role_key)
        .collect::<Result<_, _>>()?;
    Ok(RoleKeys::new(keys, dto.threshold))
}

fn role_key(dto: KeyDto) -> Result<RoleKey, TrustError> {
    Ok(RoleKey::new(
        KeyId::new(dto.keyid),
        decode_base64(&dto.ed25519)?,
        decode_base64(&dto.ml_dsa_65)?,
    ))
}
