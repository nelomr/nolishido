// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{MalformedReason, TrustError};

use super::CatalogError;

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
    /// The catalog of the pack breaks the catalog format.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// The registry index has no entry for the requested pack id.
    #[error("pack refused: revoked, no registry entry")]
    Revoked,
    /// The pack differs in the named field from what is expected of it: its registry entry at
    /// install, or the record of the installed pack at load.
    #[error("pack refused: its {0:?} differs from the expected one")]
    EntryMismatch(EntryField),
    /// The publisher of the pack is not the one recorded for its full pack id.
    #[error("pack refused: another publisher than the one recorded")]
    PublisherChanged,
    /// The highest version seen of the pack is lower than this one, and no publisher is recorded for
    /// its full pack id.
    #[error("pack refused: a version of it was seen and no publisher is recorded")]
    PublisherNotRecorded,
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

impl PackError {
    /// The stable code of this refusal, as it crosses the wasm boundary: `Trust.` followed by the
    /// trust code for a trust refusal, the code of the catalog error for a catalog refusal, else the
    /// variant name, then `.` and the reason variant name for a variant that carries one. A
    /// malformed reason this build does not name is still the `Malformed` refusal, coded by the variant
    /// name alone.
    #[must_use]
    pub fn code(&self) -> String {
        let code = match self {
            Self::Trust(error) => return format!("Trust.{}", error.code()),
            Self::Malformed(MalformedReason::Shape) => "Malformed.Shape",
            Self::Malformed(MalformedReason::Base64) => "Malformed.Base64",
            Self::Malformed(_) => "Malformed",
            Self::UnknownFormatVersion => "UnknownFormatVersion",
            Self::MissingSection(Section::Identity) => "MissingSection.Identity",
            Self::MissingSection(Section::Catalog) => "MissingSection.Catalog",
            Self::MissingSection(Section::Api) => "MissingSection.Api",
            Self::MissingSection(Section::Disclaimer) => "MissingSection.Disclaimer",
            Self::Oversized(Oversize::Pack) => "Oversized.Pack",
            Self::Oversized(Oversize::Asset) => "Oversized.Asset",
            Self::Catalog(error) => error.code(),
            Self::Revoked => "Revoked",
            Self::EntryMismatch(EntryField::Id) => "EntryMismatch.Id",
            Self::EntryMismatch(EntryField::Version) => "EntryMismatch.Version",
            Self::EntryMismatch(EntryField::Size) => "EntryMismatch.Size",
            Self::EntryMismatch(EntryField::Sha256) => "EntryMismatch.Sha256",
            Self::PublisherChanged => "PublisherChanged",
            Self::PublisherNotRecorded => "PublisherNotRecorded",
            Self::Rollback => "Rollback",
            Self::ApiHostNotAllowed => "ApiHostNotAllowed",
            Self::ModuleNotBuiltIn => "ModuleNotBuiltIn",
        };
        code.to_owned()
    }
}

/// A required section of the pack manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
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
#[non_exhaustive]
pub enum Oversize {
    /// The envelope bytes exceed the pack limit.
    Pack,
    /// A decoded asset exceeds the asset limit.
    Asset,
}

/// The field in which a pack differs from its registry entry at install, or from the record of the
/// installed pack at load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EntryField {
    /// The manifest id is not the requested pack id.
    Id,
    /// The manifest version is not the expected version.
    Version,
    /// The envelope length is not the entry size.
    Size,
    /// The envelope SHA-256 is not the expected hash.
    Sha256,
}
