// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The publishers list JSON wire format, mapped to domain types (anti-corruption layer).

use std::num::NonZeroU32;

use serde::Deserialize;

use super::json_object::JsonObject;
use super::root_metadata_json::{KeyDto, listed_role_keys};
use crate::domain::{
    ApiHost, MalformedReason, Publisher, PublisherId, Timestamp, TrustError,
    UnverifiedPublishersList, Version,
};
use crate::ports::Digest;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublishersListDto {
    version: u64,
    expires_at: u64,
    publishers: Vec<JsonObject<PublisherDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublisherDto {
    id: String,
    keys: Vec<JsonObject<KeyDto>>,
    threshold: NonZeroU32,
    api_hosts: Vec<String>,
}

/// Parses the publishers list `payload` and decodes its public keys strictly.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when the payload is not JSON, does
/// not match the publishers list format or lists a publisher id more than once, and with
/// [`MalformedReason::Base64`] when a public key is not strict base64;
/// [`TrustError::KeyIdMismatch`] when a publisher key declares another key id than the one
/// computed from its public keys through `digest`, [`TrustError::DigestUnavailable`] when `digest`
/// cannot compute a key id, and [`TrustError::RoleThresholdUnreachable`] when a publisher lists
/// fewer distinct key ids than its threshold.
pub(crate) fn parse_publishers_list(
    payload: &[u8],
    digest: &dyn Digest,
) -> Result<UnverifiedPublishersList, TrustError> {
    let JsonObject(dto) = serde_json::from_slice::<JsonObject<PublishersListDto>>(payload)
        .map_err(|_| TrustError::Malformed(MalformedReason::Shape))?;
    let publishers = dto
        .publishers
        .into_iter()
        .map(publisher)
        .collect::<Result<_, _>>()?;
    UnverifiedPublishersList::new(
        Version::new(dto.version),
        Timestamp::new(dto.expires_at),
        publishers,
        digest,
    )
}

fn publisher(JsonObject(dto): JsonObject<PublisherDto>) -> Result<Publisher, TrustError> {
    Ok(Publisher::new(
        PublisherId::new(dto.id),
        listed_role_keys(dto.keys, dto.threshold)?,
        dto.api_hosts.into_iter().map(ApiHost::new).collect(),
    ))
}
