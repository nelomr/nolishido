// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{MetadataKind, Role, SeenVersionsUnavailable};

/// Why an envelope or metadata was refused.
#[derive(Debug, thiserror::Error)]
pub enum TrustError {
    /// The envelope or metadata is not well formed.
    #[error("envelope or metadata refused as malformed")]
    Malformed(MalformedReason),
    /// Fewer distinct keys of the role signed than its threshold.
    #[error("envelope refused: signature threshold not met")]
    ThresholdNotMet,
    /// A role of the root metadata, or a publisher of the publishers list, lists fewer distinct keys than its threshold.
    #[error("metadata refused: a role or publisher has fewer keys than its threshold")]
    RoleThresholdUnreachable,
    /// The envelope carries another payload type than the one of the artefact being verified.
    #[error("envelope refused: wrong payload type")]
    WrongPayloadType,
    /// A root rotation whose version is not exactly the trusted root version plus one.
    #[error("root metadata refused: rotation version is not the next version")]
    RootVersionNotNext,
    /// The trusted root metadata delegates no keys to the role the artefact needs.
    #[error("metadata refused: the trusted root does not list the {0:?} role")]
    RoleNotListed(Role),
    /// The registry index pins another publishers list version or hash.
    #[error("registry index refused: it pins another publishers list")]
    PinMismatch,
    /// The `Digest` port could not compute a digest.
    #[error("metadata refused: digest is unavailable")]
    DigestUnavailable,
    /// The publishers list does not hold the publisher looked up.
    #[error("publisher refused: not listed in the publishers list")]
    PublisherNotListed,
    /// The metadata's `expires_at` is at or before the current time.
    #[error("metadata refused: {0:?} metadata is expired")]
    Expired(MetadataKind),
    /// The metadata's version is below the floor of the versions already seen, the embedded minimum included.
    #[error("metadata refused: {0:?} metadata version is below the seen floor")]
    Rollback(MetadataKind),
    /// The `SeenVersions` port could not read or write its record.
    #[error("metadata refused: seen versions are unavailable")]
    SeenVersionsUnavailable(#[from] SeenVersionsUnavailable),
}

/// What made an envelope or metadata malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MalformedReason {
    /// Not JSON, or a missing, unknown or wrongly typed member.
    Shape,
    /// A `payload`, `sig` or metadata public key that fails strict base64 decoding.
    Base64,
}
