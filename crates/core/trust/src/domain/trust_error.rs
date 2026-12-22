// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{MetadataKind, Role, SeenVersionsUnavailable};

/// Why an envelope or metadata was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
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
    /// The envelope of the metadata has more bytes than its kind may have.
    #[error("{0:?} metadata refused: it is over its size limit")]
    Oversized(MetadataKind),
    /// The metadata's version is below the floor of the versions already seen, the embedded minimum included.
    #[error("metadata refused: {0:?} metadata version is below the seen floor")]
    Rollback(MetadataKind),
    /// The `SeenVersions` port could not read or write its record.
    #[error("metadata refused: seen versions are unavailable")]
    SeenVersionsUnavailable(#[from] SeenVersionsUnavailable),
    /// A key id declared by root metadata or by a publisher of the publishers list differs from the key id computed from its public keys.
    #[error("metadata refused: a declared key id does not match its public keys")]
    KeyIdMismatch,
    /// A publishers list or registry index bound to another trust root id than the root it is used with.
    #[error("metadata refused: it is bound to another trust root")]
    RootMismatch,
    /// The primary root metadata does not delegate one of the six roles.
    #[error("trust roots refused: the primary root does not list the {0:?} role")]
    PrimaryRoleMissing(Role),
    /// A `registry_url` of root metadata that is not an HTTPS URL with a host and no user information.
    #[error("root metadata refused: the registry location is not an HTTPS URL")]
    RegistryUrlNotHttps,
    /// The primary root metadata carries a `registry_url`.
    #[error("trust roots refused: the primary root carries a registry location")]
    PrimaryRegistryUrl,
    /// A trust root id that is not in the list of trust roots.
    #[error("trust root refused: the trust root id is not listed")]
    TrustRootNotListed,
    /// The fingerprint confirmed out of band for a third-party root import is not its trust root id.
    #[cfg(feature = "third-party-roots")]
    #[error("root import refused: the confirmed fingerprint is not the trust root id")]
    FingerprintMismatch,
    /// Third-party root metadata imported without a `registry_url`.
    #[cfg(feature = "third-party-roots")]
    #[error("root import refused: the third-party root carries no registry location")]
    RegistryUrlMissing,
    /// A third-party root naming, or used for, a role outside `root`, `publishers` and `registry`.
    #[cfg(feature = "third-party-roots")]
    #[error("trust root refused: a third-party root is out of scope for the {0:?} role")]
    RoleOutOfScope(Role),
    /// A third-party root import whose trust root id is already listed, the primary root's included.
    #[cfg(feature = "third-party-roots")]
    #[error("root import refused: the trust root id is already listed")]
    TrustRootAlreadyListed,
}

impl TrustError {
    /// The stable code of this refusal, as it crosses the wasm boundary: the variant name, then `.`
    /// and the reason variant name for a variant that carries one.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Malformed(MalformedReason::Shape) => "Malformed.Shape",
            Self::Malformed(MalformedReason::Base64) => "Malformed.Base64",
            Self::ThresholdNotMet => "ThresholdNotMet",
            Self::RoleThresholdUnreachable => "RoleThresholdUnreachable",
            Self::WrongPayloadType => "WrongPayloadType",
            Self::RootVersionNotNext => "RootVersionNotNext",
            Self::RoleNotListed(Role::Root) => "RoleNotListed.Root",
            Self::RoleNotListed(Role::Publishers) => "RoleNotListed.Publishers",
            Self::RoleNotListed(Role::Registry) => "RoleNotListed.Registry",
            Self::RoleNotListed(Role::Release) => "RoleNotListed.Release",
            Self::RoleNotListed(Role::Licence) => "RoleNotListed.Licence",
            Self::RoleNotListed(Role::Timestamp) => "RoleNotListed.Timestamp",
            Self::PinMismatch => "PinMismatch",
            Self::DigestUnavailable => "DigestUnavailable",
            Self::PublisherNotListed => "PublisherNotListed",
            Self::Expired(MetadataKind::Root) => "Expired.Root",
            Self::Expired(MetadataKind::PublishersList) => "Expired.PublishersList",
            Self::Expired(MetadataKind::RegistryIndex) => "Expired.RegistryIndex",
            Self::Oversized(MetadataKind::Root) => "Oversized.Root",
            Self::Oversized(MetadataKind::PublishersList) => "Oversized.PublishersList",
            Self::Oversized(MetadataKind::RegistryIndex) => "Oversized.RegistryIndex",
            Self::Rollback(MetadataKind::Root) => "Rollback.Root",
            Self::Rollback(MetadataKind::PublishersList) => "Rollback.PublishersList",
            Self::Rollback(MetadataKind::RegistryIndex) => "Rollback.RegistryIndex",
            Self::SeenVersionsUnavailable(_) => "SeenVersionsUnavailable",
            Self::KeyIdMismatch => "KeyIdMismatch",
            Self::RootMismatch => "RootMismatch",
            Self::PrimaryRoleMissing(Role::Root) => "PrimaryRoleMissing.Root",
            Self::PrimaryRoleMissing(Role::Publishers) => "PrimaryRoleMissing.Publishers",
            Self::PrimaryRoleMissing(Role::Registry) => "PrimaryRoleMissing.Registry",
            Self::PrimaryRoleMissing(Role::Release) => "PrimaryRoleMissing.Release",
            Self::PrimaryRoleMissing(Role::Licence) => "PrimaryRoleMissing.Licence",
            Self::PrimaryRoleMissing(Role::Timestamp) => "PrimaryRoleMissing.Timestamp",
            Self::RegistryUrlNotHttps => "RegistryUrlNotHttps",
            Self::PrimaryRegistryUrl => "PrimaryRegistryUrl",
            Self::TrustRootNotListed => "TrustRootNotListed",
            #[cfg(feature = "third-party-roots")]
            Self::FingerprintMismatch => "FingerprintMismatch",
            #[cfg(feature = "third-party-roots")]
            Self::RegistryUrlMissing => "RegistryUrlMissing",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Root) => "RoleOutOfScope.Root",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Publishers) => "RoleOutOfScope.Publishers",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Registry) => "RoleOutOfScope.Registry",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Release) => "RoleOutOfScope.Release",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Licence) => "RoleOutOfScope.Licence",
            #[cfg(feature = "third-party-roots")]
            Self::RoleOutOfScope(Role::Timestamp) => "RoleOutOfScope.Timestamp",
            #[cfg(feature = "third-party-roots")]
            Self::TrustRootAlreadyListed => "TrustRootAlreadyListed",
        }
    }
}

/// What made an envelope or metadata malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MalformedReason {
    /// Not JSON, or a missing, unknown or wrongly typed member, or a repeated signature.
    Shape,
    /// A `payload`, `sig` or metadata public key that fails strict base64 decoding.
    Base64,
}
