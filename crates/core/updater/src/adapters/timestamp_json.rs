// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The timestamp JSON wire format, mapped to domain types (anti-corruption layer).

use nolishido_trust::{JsonObject, Timestamp, sha256_from_lowercase_hex};
use serde::Deserialize;

use crate::domain::{ReleaseVersion, TimestampDocument, UpdaterError};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TimestampDto {
    manifest_sha256: String,
    version: String,
    expires_at: u64,
}

impl TimestampDocument {
    /// Parses the timestamp from its payload bytes, strictly.
    ///
    /// # Errors
    ///
    /// [`UpdaterError::TimestampMalformed`] when the payload is not a well-formed timestamp.
    pub fn parse(payload: &[u8]) -> Result<Self, UpdaterError> {
        let JsonObject(dto) = serde_json::from_slice::<JsonObject<TimestampDto>>(payload)
            .map_err(|_| UpdaterError::TimestampMalformed)?;
        timestamp_document(&dto).ok_or(UpdaterError::TimestampMalformed)
    }
}

/// The timestamp `dto` writes, `None` when its hash or version breaks the format.
fn timestamp_document(dto: &TimestampDto) -> Option<TimestampDocument> {
    Some(TimestampDocument::new(
        sha256_from_lowercase_hex(&dto.manifest_sha256)?,
        ReleaseVersion::parse(&dto.version)?,
        Timestamp::new(dto.expires_at),
    ))
}
