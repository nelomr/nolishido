// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{MalformedReason, TrustError};

/// Why a pack was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PackError {
    /// An envelope, trust or port failure, as the trust chain reports it.
    #[error(transparent)]
    Trust(#[from] TrustError),
    /// The pack manifest is not well formed.
    #[error("pack manifest refused as malformed")]
    Malformed(MalformedReason),
    /// The pack manifest declares a `format_version` this build does not know.
    #[error("pack manifest refused: unknown format version")]
    UnknownFormatVersion,
    /// The pack manifest lacks a required section.
    #[error("pack manifest refused: the {0:?} section is missing")]
    MissingSection(Section),
    /// The pack, or one of its assets, exceeds its size limit.
    #[error("pack refused: the {0:?} size limit is exceeded")]
    Oversized(Oversize),
    /// The registry index has no entry for the requested pack id.
    #[error("pack refused: revoked, no registry entry")]
    Revoked,
    /// The pack differs from its registry entry in the named field.
    #[error("pack refused: its {0:?} differs from its registry entry")]
    EntryMismatch(EntryField),
    /// The pack version is lower than the highest version seen.
    #[error("pack refused: rollback below the highest version seen")]
    Rollback,
    /// The pack names an API host its publisher does not allow.
    #[error("pack refused: an API host is not allowed for its publisher")]
    ApiHostNotAllowed,
    /// The pack requires a module this build does not have built in.
    #[error("pack refused: a required module is not built in")]
    ModuleNotBuiltIn,
}

/// A required section of the pack manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// The `identity` member.
    Identity,
    /// The `catalog` member.
    Catalog,
    /// The `api` member.
    Api,
    /// The `disclaimer` member.
    Disclaimer,
}

/// The size limit a pack exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Oversize {
    /// The envelope bytes exceed the pack limit.
    Pack,
    /// A decoded asset exceeds the asset limit.
    Asset,
}

/// The field of the registry entry a pack differs from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryField {
    /// The manifest id is not the requested pack id.
    Id,
    /// The manifest version is not the entry version.
    Version,
    /// The envelope length is not the entry size.
    Size,
    /// The envelope SHA-256 is not the entry hash.
    Sha256,
}
