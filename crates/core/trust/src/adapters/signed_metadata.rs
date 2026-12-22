// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::envelope_verification::verify_envelope;
use crate::domain::{
    MetadataKind, TrustError, VerifiedEnvelope, VerifiedRoot, of_reserved_payload_type,
};
use crate::ports::SignatureAlgorithm;

/// The list or index of `kind` that `envelope` carries, accepted by its role in `root`; its content
/// is not read.
///
/// # Errors
///
/// In this order: [`TrustError::Oversized`] when `envelope` is over the limit of `kind`,
/// [`TrustError::RoleNotListed`] when `root` does not delegate the role of `kind`,
/// [`TrustError::Malformed`] when the envelope is not well formed, [`TrustError::ThresholdNotMet`]
/// when fewer distinct keys of the role signed than its threshold, and
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(super) fn signed_metadata(
    kind: MetadataKind,
    envelope: &[u8],
    root: &VerifiedRoot,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<VerifiedEnvelope, TrustError> {
    kind.require_within_limit(envelope.len())?;
    let role = kind.role();
    let verified = verify_envelope(envelope, root.require_role(role)?, algorithms)?;
    of_reserved_payload_type(role, verified)
}
