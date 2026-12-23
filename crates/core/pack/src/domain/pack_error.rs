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
    #[non_exhaustive]
    Malformed {
        /// What is wrong with its form.
        reason: MalformedReason,
    },
    /// The pack manifest declares a `format_version` this build does not know.
    #[error("pack manifest refused: unknown format version")]
    UnknownFormatVersion,
    /// The pack manifest lacks a required section.
    #[error("pack manifest refused: the {section:?} section is missing")]
    #[non_exhaustive]
    MissingSection {
        /// The section that is missing.
        section: Section,
    },
    /// The pack, one of its assets or the number of values of its manifest exceeds its limit.
    #[error("pack refused: over its {limit:?} limit")]
    #[non_exhaustive]
    Oversized {
        /// The limit that is exceeded.
        limit: Oversize,
    },
    /// The catalog of the pack breaks the catalog format.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// A member of the pack manifest breaks its rule.
    #[error("pack manifest refused: the rule of {fault:?} is broken")]
    #[non_exhaustive]
    Member {
        /// The rule that is broken.
        fault: MemberFault,
    },
    /// The registry index has no entry for the requested pack id.
    #[error("pack refused: revoked, no registry entry")]
    Revoked,
    /// The pack differs in the named field from what is expected of it: its registry entry at
    /// install, or the record of the installed pack at load.
    #[error("pack refused: its {field:?} differs from the expected one")]
    #[non_exhaustive]
    EntryMismatch {
        /// The field that differs.
        field: EntryField,
    },
    /// The publisher of the pack is not the one recorded for its full pack id.
    #[error("pack refused: another publisher than the one recorded")]
    PublisherChanged,
    /// The pack was seen before and no publisher is recorded for its full pack id; only the highest
    /// version seen passes, when a threshold of its publisher's current keys have reached it.
    #[error("pack refused: a version of it was seen and no publisher is recorded")]
    PublisherNotRecorded,
    /// The pack version is lower than the highest one that a threshold of its publisher's current keys
    /// have reached.
    #[error("pack refused: rollback below the version floor")]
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
            Self::Malformed { reason } => malformed_code(*reason),
            Self::UnknownFormatVersion => "UnknownFormatVersion",
            Self::MissingSection { section } => missing_section_code(*section),
            Self::Oversized { limit } => oversized_code(*limit),
            Self::Catalog(error) => error.code(),
            Self::Member { fault } => member_code(*fault),
            Self::Revoked => "Revoked",
            Self::EntryMismatch { field } => entry_mismatch_code(*field),
            Self::PublisherChanged => "PublisherChanged",
            Self::PublisherNotRecorded => "PublisherNotRecorded",
            Self::Rollback => "Rollback",
            Self::ApiHostNotAllowed => "ApiHostNotAllowed",
            Self::ModuleNotBuiltIn => "ModuleNotBuiltIn",
        };
        code.to_owned()
    }
}

/// The code of the refusal of a manifest that is not well formed, for `reason`.
fn malformed_code(reason: MalformedReason) -> &'static str {
    match reason {
        MalformedReason::Shape => "Malformed.Shape",
        MalformedReason::Base64 => "Malformed.Base64",
        _ => "Malformed",
    }
}

/// The code of the refusal of a manifest without `section`.
fn missing_section_code(section: Section) -> &'static str {
    match section {
        Section::Identity => "MissingSection.Identity",
        Section::Catalog => "MissingSection.Catalog",
        Section::Api => "MissingSection.Api",
        Section::Disclaimer => "MissingSection.Disclaimer",
    }
}

/// The code of the refusal of a pack over `limit`.
fn oversized_code(limit: Oversize) -> &'static str {
    match limit {
        Oversize::Pack => "Oversized.Pack",
        Oversize::Asset => "Oversized.Asset",
        Oversize::Values => "Oversized.Values",
    }
}

/// The code of the refusal of a manifest with `fault`.
fn member_code(fault: MemberFault) -> &'static str {
    match fault {
        MemberFault::Id => "Member.Id",
        MemberFault::Publisher => "Member.Publisher",
        MemberFault::Version => "Member.Version",
        MemberFault::NameLanguages => "Member.NameLanguages",
        MemberFault::Name => "Member.Name",
        MemberFault::ApiHost => "Member.ApiHost",
        MemberFault::DisclaimerLanguages => "Member.DisclaimerLanguages",
        MemberFault::Disclaimer => "Member.Disclaimer",
        MemberFault::RequiredModule => "Member.RequiredModule",
        MemberFault::AssetName => "Member.AssetName",
        MemberFault::AssetMediaType => "Member.AssetMediaType",
    }
}

/// The code of the refusal of a pack that differs in `field`.
fn entry_mismatch_code(field: EntryField) -> &'static str {
    match field {
        EntryField::Id => "EntryMismatch.Id",
        EntryField::Version => "EntryMismatch.Version",
        EntryField::Size => "EntryMismatch.Size",
        EntryField::Sha256 => "EntryMismatch.Sha256",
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

/// The limit a pack exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Oversize {
    /// The envelope bytes exceed the pack limit.
    Pack,
    /// A decoded asset exceeds the asset limit.
    Asset,
    /// The manifest holds too many JSON values besides its catalog.
    Values,
}

/// The rule of a member of the pack manifest that is broken. When several are, it is one of them, and
/// which one is not promised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MemberFault {
    /// The `id` is not an id of 1 to 64 characters.
    Id,
    /// The `publisher` is not an id of 1 to 64 characters.
    Publisher,
    /// The `version` is not from 1 to 9007199254740991.
    Version,
    /// The texts of `identity.name` are not in exactly the languages of the catalog.
    NameLanguages,
    /// A text of `identity.name` is not a safe name of a pack.
    Name,
    /// `api.hosts` is not exactly one host name.
    ApiHost,
    /// The texts of `disclaimer.text` are not in exactly the languages of the catalog.
    DisclaimerLanguages,
    /// A text of `disclaimer.text` is not a safe legal text.
    Disclaimer,
    /// An entry of `required_modules` is not an id of 1 to 64 characters.
    RequiredModule,
    /// The name of an asset is not an id of 1 to 64 characters.
    AssetName,
    /// The `media_type` of an asset is not a listed one.
    AssetMediaType,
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
