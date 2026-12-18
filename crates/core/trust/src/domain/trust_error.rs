// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why an envelope or metadata was refused.
#[derive(Debug, thiserror::Error)]
pub enum TrustError {
    /// The envelope or metadata is not well formed.
    #[error("envelope or metadata refused as malformed")]
    Malformed(MalformedReason),
    /// Fewer distinct keys of the role signed than its threshold.
    #[error("envelope refused: signature threshold not met")]
    ThresholdNotMet,
    /// A role of the root metadata lists fewer distinct keys than its threshold.
    #[error("root metadata refused: a role has fewer keys than its threshold")]
    RoleThresholdUnreachable,
    /// The envelope carries another payload type than the root metadata payload type.
    #[error("root metadata refused: wrong payload type")]
    WrongPayloadType,
    /// A root rotation whose version is not exactly the trusted root version plus one.
    #[error("root metadata refused: rotation version is not the next version")]
    RootVersionNotNext,
}

/// What made an envelope or metadata malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MalformedReason {
    /// Not JSON, or a missing, unknown or wrongly typed member.
    Shape,
    /// A `payload`, `sig` or metadata public key that fails strict base64 decoding.
    Base64,
}
