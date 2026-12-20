// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{Role, TrustError, VerifiedEnvelope};

/// The payload type reserved for the artefacts that `role` signs: root metadata for `root`, the
/// publishers list for `publishers`, the registry index for `registry`, the release manifest for
/// `release`, the licence token for `licence` and the timestamp for `timestamp`.
pub(crate) fn reserved_payload_type(role: Role) -> &'static str {
    match role {
        Role::Root => "application/vnd.nolishido.root+json",
        Role::Publishers => "application/vnd.nolishido.publishers-list+json",
        Role::Registry => "application/vnd.nolishido.registry-index+json",
        Role::Release => "application/vnd.nolishido.release-manifest+json",
        Role::Licence => "application/vnd.nolishido.licence+json",
        Role::Timestamp => "application/vnd.nolishido.timestamp+json",
    }
}

/// `envelope`, which must carry the payload type reserved for `role`.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(crate) fn of_reserved_payload_type(
    role: Role,
    envelope: VerifiedEnvelope,
) -> Result<VerifiedEnvelope, TrustError> {
    if envelope.payload_type() == reserved_payload_type(role) {
        Ok(envelope)
    } else {
        Err(TrustError::WrongPayloadType)
    }
}
