// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The registry index JSON wire format, mapped to domain types (anti-corruption layer).

use serde::Deserialize;

use super::json_object::JsonObject;
use crate::domain::{
    MalformedReason, PackEntry, PackId, PublishersListPin, Timestamp, TrustError,
    UnverifiedRegistryIndex, Version,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryIndexDto {
    version: u64,
    expires_at: u64,
    publishers_list: JsonObject<PinDto>,
    packs: Vec<JsonObject<PackDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinDto {
    version: u64,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackDto {
    id: String,
    version: u64,
    sha256: String,
    size: u64,
}

/// Parses the registry index `payload` and decodes its SHA-256 hashes.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when the payload is not JSON, does
/// not match the registry index format, holds a `sha256` that is not 64 lowercase hex digits or
/// lists a pack id more than once.
pub(crate) fn parse_registry_index(payload: &[u8]) -> Result<UnverifiedRegistryIndex, TrustError> {
    let JsonObject(dto) = serde_json::from_slice::<JsonObject<RegistryIndexDto>>(payload)
        .map_err(|_| TrustError::Malformed(MalformedReason::Shape))?;
    let JsonObject(pin) = dto.publishers_list;
    let packs = dto
        .packs
        .into_iter()
        .map(pack_entry)
        .collect::<Result<_, _>>()?;
    UnverifiedRegistryIndex::new(
        Version::new(dto.version),
        Timestamp::new(dto.expires_at),
        PublishersListPin::new(Version::new(pin.version), decode_sha256(&pin.sha256)?),
        packs,
    )
}

fn pack_entry(JsonObject(dto): JsonObject<PackDto>) -> Result<PackEntry, TrustError> {
    Ok(PackEntry::new(
        PackId::new(dto.id),
        Version::new(dto.version),
        decode_sha256(&dto.sha256)?,
        dto.size,
    ))
}

/// Decodes `hex`, the lowercase hex of a 32-byte SHA-256 (exactly 64 digits).
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when `hex` has another length or a
/// digit outside `0-9a-f`.
fn decode_sha256(hex: &str) -> Result<[u8; 32], TrustError> {
    hex.as_bytes()
        .chunks(2)
        .map(hex_byte)
        .collect::<Option<Vec<u8>>>()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(TrustError::Malformed(MalformedReason::Shape))
}

/// The byte two lowercase hex digits write, `None` for a lone or non-lowercase-hex digit.
fn hex_byte(digits: &[u8]) -> Option<u8> {
    let [high, low] = digits else {
        return None;
    };
    Some(hex_digit(*high)? * 16 + hex_digit(*low)?)
}

/// The value of one lowercase hex digit, `None` for any other byte.
fn hex_digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}
