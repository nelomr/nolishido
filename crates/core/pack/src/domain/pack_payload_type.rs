// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{TrustError, VerifiedEnvelope};

/// The `payloadType` of a pack envelope.
pub(crate) const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";

/// The payload of a verified pack envelope.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type than
/// [`PACK_PAYLOAD_TYPE`].
pub(crate) fn pack_payload(envelope: &VerifiedEnvelope) -> Result<&[u8], TrustError> {
    if envelope.payload_type() == PACK_PAYLOAD_TYPE {
        Ok(envelope.payload())
    } else {
        Err(TrustError::WrongPayloadType)
    }
}
