// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The update record's format: a JSON object with the time of the last confirmed check and the
//! release manifest envelope, as an object, left out when there is none.

use nolishido_trust::{JsonObject, Timestamp};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::domain::UpdateRecord;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateRecordDto {
    confirmed_at: u64,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    release_manifest: Option<Map<String, Value>>,
}

impl UpdateRecord {
    /// The record that `bytes` hold, `None` when they are malformed: the whole file is ignored.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let JsonObject(dto) = serde_json::from_slice::<JsonObject<UpdateRecordDto>>(bytes).ok()?;
        let release_manifest = dto
            .release_manifest
            .map(|envelope| serde_json::to_vec(&envelope))
            .transpose()
            .ok()?;
        Some(Self::new(
            Timestamp::new(dto.confirmed_at),
            release_manifest,
        ))
    }
}

/// The bytes that hold `record`; `None` when it cannot be serialised.
pub(super) fn update_record_bytes(record: &UpdateRecord) -> Option<Vec<u8>> {
    let release_manifest = record
        .release_manifest()
        .map(serde_json::from_slice)
        .transpose()
        .ok()?;
    let dto = UpdateRecordDto {
        confirmed_at: record.confirmed_at().get(),
        release_manifest,
    };
    serde_json::to_vec(&dto).ok()
}

/// A member that, when present, holds an object: `null` is refused, so absent is the one way to
/// write "no release manifest".
fn present_object<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Map<String, Value>>, D::Error> {
    Map::deserialize(deserializer).map(Some)
}
