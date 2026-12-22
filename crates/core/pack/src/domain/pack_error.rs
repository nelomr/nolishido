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
    /// The pack, one of its assets or the number of values of its manifest exceeds its limit.
    #[error("pack refused: over its {0:?} limit")]
    Oversized(Oversize),
    /// The catalog of the pack breaks the catalog format.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// A member of the pack manifest breaks its rule.
    #[error("pack manifest refused: the rule of {0:?} is broken")]
    Member(MemberFault),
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
            Self::Oversized(Oversize::Values) => "Oversized.Values",
            Self::Catalog(error) => error.code(),
            Self::Member(MemberFault::Id) => "Member.Id",
            Self::Member(MemberFault::Publisher) => "Member.Publisher",
            Self::Member(MemberFault::Version) => "Member.Version",
            Self::Member(MemberFault::NameLanguages) => "Member.NameLanguages",
            Self::Member(MemberFault::Name) => "Member.Name",
            Self::Member(MemberFault::ApiHost) => "Member.ApiHost",
            Self::Member(MemberFault::DisclaimerLanguages) => "Member.DisclaimerLanguages",
            Self::Member(MemberFault::Disclaimer) => "Member.Disclaimer",
            Self::Member(MemberFault::RequiredModule) => "Member.RequiredModule",
            Self::Member(MemberFault::AssetName) => "Member.AssetName",
            Self::Member(MemberFault::AssetMediaType) => "Member.AssetMediaType",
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
    /// An entry of `api.hosts` is not a host name.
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
