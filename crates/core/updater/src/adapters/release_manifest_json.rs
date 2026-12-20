// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release manifest JSON wire format, mapped to domain types (anti-corruption layer).

use std::collections::BTreeMap;

use nolishido_trust::{JsonObject, Timestamp, sha256_from_lowercase_hex};
use serde::{Deserialize, Deserializer};

use super::unique_name_map::UniqueNameMap;
use crate::domain::{ReleaseManifest, ReleaseTarget, ReleaseVersion, TargetKey, UpdaterError};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseManifestDto {
    version: String,
    targets: UniqueNameMap<JsonObject<ReleaseTargetDto>>,
    minisign_public_key: String,
    #[serde(default, deserialize_with = "present_string")]
    notes: Option<String>,
    published_at: u64,
    expires_at: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseTargetDto {
    url: String,
    sha256: String,
    size: u64,
}

impl ReleaseManifest {
    /// Parses the release manifest from its payload bytes, strictly.
    ///
    /// # Errors
    ///
    /// [`UpdaterError::ManifestMalformed`] when the payload is not a well-formed release manifest.
    pub fn parse(payload: &[u8]) -> Result<Self, UpdaterError> {
        let JsonObject(dto) = serde_json::from_slice::<JsonObject<ReleaseManifestDto>>(payload)
            .map_err(|_| UpdaterError::ManifestMalformed)?;
        release_manifest(dto).ok_or(UpdaterError::ManifestMalformed)
    }
}

/// The release manifest `dto` writes, `None` when one of its values breaks the format.
fn release_manifest(dto: ReleaseManifestDto) -> Option<ReleaseManifest> {
    let targets = dto
        .targets
        .into_entries()
        .map(release_target)
        .collect::<Option<BTreeMap<_, _>>>()?;
    ReleaseManifest::new(
        ReleaseVersion::parse(&dto.version)?,
        targets,
        dto.minisign_public_key,
        Timestamp::new(dto.published_at),
        Timestamp::new(dto.expires_at),
    )
    .map(|manifest| manifest.with_notes(dto.notes))
}

/// The target key and target one `targets` entry writes, `None` when either breaks the format.
fn release_target(
    (key, JsonObject(dto)): (String, JsonObject<ReleaseTargetDto>),
) -> Option<(TargetKey, ReleaseTarget)> {
    let target = ReleaseTarget::new(&dto.url, sha256_from_lowercase_hex(&dto.sha256)?, dto.size)?;
    Some((TargetKey::parse(&key)?, target))
}

/// A member that, when present, holds a string: `null` is refused, so absent is the one way to
/// write "no notes".
fn present_string<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}
