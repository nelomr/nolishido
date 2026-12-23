// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The publisher peek (install step 4): the publisher a pack manifest names, read before the
//! signature is checked, only to find the publisher's keys that `verified_pack` checks it against.

use nolishido_trust::{JsonObject, MalformedReason, PublisherId, parse_envelope};
use serde::Deserialize;

use crate::domain::{PACK_PAYLOAD_TYPE, PackError};

/// The non-strict probe: only `publisher`, every other member ignored.
#[derive(Deserialize)]
struct PublisherProbe {
    publisher: String,
}

/// The publisher the manifest of the pack `envelope` names; the signatures are not checked yet.
///
/// # Errors
///
/// [`PackError::Trust`] when the envelope is malformed or carries another payload type than the
/// pack payload type; [`PackError::Malformed`] with [`MalformedReason::Shape`] when the manifest is
/// not a JSON object or its `publisher` is missing or not a string.
pub(super) fn peek_publisher(envelope: &[u8]) -> Result<PublisherId, PackError> {
    let envelope = parse_envelope(envelope)?;
    let payload = envelope.payload_of_type(PACK_PAYLOAD_TYPE)?;
    let JsonObject(probe) =
        serde_json::from_slice::<JsonObject<PublisherProbe>>(payload).map_err(|_| {
            PackError::Malformed {
                reason: MalformedReason::Shape,
            }
        })?;
    Ok(PublisherId::new(probe.publisher))
}
