// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The catalog JSON format, mapped to the domain catalog (anti-corruption layer).
//!
//! Two parses, as the manifest: a non-strict probe reads `catalog_schema` first, so an unknown
//! schema is reported as such and never as an unknown member; then the strict DTOs refuse
//! unknown members, `null`, values of another type and repeated names at every level. Between them the
//! values are only counted, so a text with too many is refused before any of them is built. The catalog of
//! a pack is read in the same way from the text of its manifest, where only the member `catalog` counts.
//!
//! One set of DTOs reads every known schema: a member that only a later schema has is optional in them, and
//! `catalog_members` refuses it in an earlier one.
//!
//! An object with a variant (`is`, `as`) is one DTO with every member optional: a serde
//! enum tagged by that member gives no line and column for a fault inside it, and can accept a member
//! of another variant. `catalog_members` checks which members each variant takes.

use std::ops::RangeInclusive;

use nolishido_trust::JsonObject;
use serde::Deserialize;
use serde_json::Number;

use super::catalog_members::catalog_parts;
use super::present_member::present;
use super::unique_name_map::UniqueNameMap;
use super::value_count::{holds_more_values, member_holds_more_values};
use crate::domain::{
    Catalog, CatalogError, CatalogFault, MOST_VALUES, MemberPointer, require_bounded_values,
};

/// Each `catalog_schema` this build knows.
const KNOWN_CATALOG_SCHEMAS: RangeInclusive<u64> = 1..=3;

/// The non-strict probe: only `catalog_schema`, every other member ignored.
#[derive(Deserialize)]
struct CatalogSchemaProbe {
    catalog_schema: Number,
}

/// The member `catalog` of a pack manifest, read as `T`; every other member is ignored.
#[derive(Deserialize)]
struct CatalogMember<T> {
    catalog: JsonObject<T>,
}

/// One text in each language.
pub(super) type LanguageTextDto = UniqueNameMap<String>;

/// A list of texts in each language.
pub(super) type LanguageTextsDto = UniqueNameMap<Vec<String>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CatalogDto {
    /// Known already: the probe judges it before this parse.
    pub(super) catalog_schema: u64,
    pub(super) languages: Vec<String>,
    pub(super) words: UniqueNameMap<LanguageTextDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) tables: Option<UniqueNameMap<UniqueNameMap<LanguageTextDto>>>,
    pub(super) kinds: UniqueNameMap<JsonObject<KindDto>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) scopes: Option<Vec<JsonObject<ScopeDto>>>,
    pub(super) topics: Vec<JsonObject<TopicDto>>,
    pub(super) profiles: Vec<JsonObject<ProfileDto>>,
    pub(super) types: Vec<JsonObject<TypeDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScopeDto {
    pub(super) id: String,
    pub(super) title: LanguageTextDto,
    pub(super) keywords: LanguageTextsDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TopicDto {
    pub(super) id: String,
    pub(super) title: LanguageTextDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProfileDto {
    pub(super) id: String,
    pub(super) title: LanguageTextDto,
    pub(super) description: LanguageTextDto,
    pub(super) default_mode: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct KindDto {
    #[serde(rename = "is")]
    pub(super) form: String,
    #[serde(default, deserialize_with = "present")]
    pub(super) pattern: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) values: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) min: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub(super) max: Option<u64>,
    pub(super) hint: LanguageTextDto,
    #[serde(default, deserialize_with = "present")]
    pub(super) help: Option<LanguageTextDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) example: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) aliases: Option<UniqueNameMap<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TypeDto {
    pub(super) id: String,
    pub(super) topic: String,
    #[serde(default, deserialize_with = "present")]
    pub(super) scope: Option<String>,
    pub(super) profiles: Vec<String>,
    pub(super) title: LanguageTextDto,
    pub(super) examples: LanguageTextsDto,
    pub(super) keywords: LanguageTextsDto,
    pub(super) inputs: Vec<JsonObject<InputDto>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) by_order: Option<Vec<String>>,
    pub(super) routes: Vec<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) listed_only: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    pub(super) answer: Option<Vec<JsonObject<BlockDto>>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) refusals: Option<Vec<JsonObject<RuleDto>>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InputDto {
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) required: bool,
    pub(super) description: LanguageTextDto,
    #[serde(default, deserialize_with = "present")]
    pub(super) send: Option<JsonObject<SendDto>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) max_items: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub(super) marks: Option<LanguageTextsDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) only_marked: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    pub(super) not_beside: Option<LanguageTextsDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) when_left_out: Option<LanguageTextDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) counts: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) help: Option<LanguageTextDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) units: Option<Vec<JsonObject<UnitDto>>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UnitDto {
    #[serde(default, deserialize_with = "present")]
    pub(super) of: Option<String>,
    pub(super) name: LanguageTextDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SendDto {
    #[serde(rename = "in")]
    pub(super) part: String,
    pub(super) name: String,
    #[serde(default, deserialize_with = "present")]
    pub(super) split: Option<JsonObject<SplitDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SplitDto {
    pub(super) at: String,
    pub(super) rest: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RuleDto {
    pub(super) over: JsonObject<OverDto>,
    pub(super) answer: Vec<JsonObject<BlockDto>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OverDto {
    pub(super) path: String,
    pub(super) input: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BlockDto {
    pub(super) text: LanguageTextDto,
    #[serde(default, deserialize_with = "present")]
    pub(super) values: Option<UniqueNameMap<JsonObject<ValueDto>>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) if_present: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) rows: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) from: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) unavailable: Option<LanguageTextDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ValueDto {
    pub(super) path: String,
    #[serde(rename = "as")]
    pub(super) format: String,
    #[serde(default, deserialize_with = "present", rename = "else")]
    pub(super) second_path: Option<String>,
    #[serde(default, deserialize_with = "present", rename = "null")]
    pub(super) null_word: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) unit: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) table: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) before: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub(super) text: Option<LanguageTextDto>,
    #[serde(default, deserialize_with = "present")]
    pub(super) values: Option<UniqueNameMap<JsonObject<ValueDto>>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) label: Option<LanguageTextDto>,
}

/// Parses a catalog: its `catalog_schema`, then its number of values, then the strict
/// format of that schema, then every rule over its content.
///
/// # Errors
///
/// [`CatalogError`] with the first fault and its place: `Catalog.UnknownSchema` for a
/// `catalog_schema` this build does not know, before any other member is judged; `Catalog.Shape`
/// when the text is not JSON or its members are not those of the format; else the code of the rule
/// the catalog breaks.
pub fn parse_catalog(catalog: &[u8]) -> Result<Catalog, CatalogError> {
    let JsonObject(probe) = parse_object::<CatalogSchemaProbe>(catalog)?;
    require_known_schema(&probe.catalog_schema)?;
    let is_over_limit =
        holds_more_values(catalog, MOST_VALUES).map_err(|error| unreadable(&error))?;
    require_bounded_values(is_over_limit)?;
    let JsonObject(dto) = parse_object::<CatalogDto>(catalog)?;
    Catalog::new(catalog_parts(dto)?)
}

/// As [`parse_catalog`], for the member `catalog` of the pack manifest `manifest`. A line and column are
/// those of the manifest; a pointer starts at the catalog.
///
/// # Errors
///
/// Those of [`parse_catalog`].
pub(super) fn parse_catalog_member(manifest: &[u8]) -> Result<Catalog, CatalogError> {
    let JsonObject(probe) = parse_object::<CatalogMember<CatalogSchemaProbe>>(manifest)?;
    require_known_schema(&probe.catalog.0.catalog_schema)?;
    let is_over_limit = member_holds_more_values(manifest, "catalog", MOST_VALUES)
        .map_err(|error| unreadable(&error))?;
    require_bounded_values(is_over_limit)?;
    let JsonObject(dto) = parse_object::<CatalogMember<CatalogDto>>(manifest)?;
    Catalog::new(catalog_parts(dto.catalog.0)?)
}

/// Parses `text` as a JSON object of `T`.
fn parse_object<'de, T: Deserialize<'de>>(text: &'de [u8]) -> Result<JsonObject<T>, CatalogError> {
    serde_json::from_slice(text).map_err(|error| unreadable(&error))
}

/// The refusal of a text `serde_json` cannot read. The text of `error` is dropped, since it repeats
/// names of the catalog; its line and column are kept.
fn unreadable(error: &serde_json::Error) -> CatalogError {
    CatalogError::unreadable(error.line(), error.column())
}

/// Accepts a known schema; any other integer of 64 bits is an unknown one, and any other number is
/// no schema at all.
fn require_known_schema(schema: &Number) -> Result<(), CatalogError> {
    if schema
        .as_u64()
        .is_some_and(|schema| KNOWN_CATALOG_SCHEMAS.contains(&schema))
    {
        return Ok(());
    }
    let fault = if schema.is_u64() || schema.is_i64() {
        CatalogFault::UnknownSchema
    } else {
        CatalogFault::Shape
    };
    Err(CatalogError::at_pointer(
        fault,
        &MemberPointer::Catalog.member("catalog_schema"),
    ))
}
