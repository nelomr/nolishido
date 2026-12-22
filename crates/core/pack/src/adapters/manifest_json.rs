// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The pack manifest JSON wire format, mapped to the domain manifest (anti-corruption layer).
//!
//! Two-step parse: a non-strict probe reads `format_version` first, so an unknown version is
//! reported as such and never as an unknown member; then the strict version-1 DTO refuses unknown
//! members, non-object values and repeated names at every level it reads. The strict parse only checks
//! that `catalog` is an object; `catalog_json` reads its contents, after every other check.

use std::collections::BTreeSet;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    ApiHost, JsonObject, MalformedReason, ModuleId, PackId, PublisherId, Version,
};
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Map, Value};

use super::catalog_json::parse_catalog_member;
use super::present_member::present;
use super::unique_name_map::UniqueNameMap;
use crate::domain::{
    Manifest, PackError, Section, require_asset_size, require_known_format_version,
    require_sections,
};

/// The non-strict probe: only `format_version`, every other member ignored.
#[derive(Deserialize)]
struct FormatVersionProbe {
    format_version: u64,
}

/// A schemaless section: any JSON object, its contents unchecked until its schema exists.
type SchemalessSection = Map<String, Value>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestDto {
    // Read by the probe; declared here so the strict parse knows the member.
    #[serde(rename = "format_version")]
    _format_version: u64,
    id: String,
    publisher: String,
    version: u64,
    #[serde(default, deserialize_with = "present")]
    identity: Option<JsonObject<IdentityDto>>,
    #[serde(default, deserialize_with = "present")]
    catalog: Option<JsonObject<IgnoredAny>>,
    #[serde(default, deserialize_with = "present")]
    api: Option<JsonObject<ApiDto>>,
    #[serde(default, deserialize_with = "present")]
    disclaimer: Option<JsonObject<DisclaimerDto>>,
    #[serde(rename = "theme", default, deserialize_with = "present")]
    _theme: Option<SchemalessSection>,
    #[serde(rename = "companion", default, deserialize_with = "present")]
    _companion: Option<SchemalessSection>,
    #[serde(rename = "blocks", default, deserialize_with = "present")]
    _blocks: Option<SchemalessSection>,
    #[serde(rename = "entity_kinds", default, deserialize_with = "present")]
    _entity_kinds: Option<SchemalessSection>,
    #[serde(rename = "onboarding", default, deserialize_with = "present")]
    _onboarding: Option<SchemalessSection>,
    #[serde(default, deserialize_with = "present")]
    required_modules: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    assets: Option<UniqueNameMap<JsonObject<AssetDto>>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IdentityDto {
    #[serde(rename = "name")]
    _name: UniqueNameMap<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApiDto {
    hosts: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DisclaimerDto {
    #[serde(rename = "text")]
    _text: UniqueNameMap<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssetDto {
    #[serde(rename = "media_type")]
    _media_type: String,
    data: String,
}

/// Parses the pack manifest `payload`: its `format_version`, then the strict version-1 format, its
/// required sections, each asset's base64 data and decoded size, and last its catalog.
///
/// # Errors
///
/// [`PackError::Malformed`] with [`MalformedReason::Shape`] when the payload is not a JSON object,
/// lacks an integer `format_version` or does not match the version-1 format (an unknown member, a
/// non-object or `null` section, a repeated name in a map it reads);
/// [`PackError::UnknownFormatVersion`] for a `format_version` this build does not know;
/// [`PackError::MissingSection`] for the first missing required section; [`PackError::Malformed`]
/// with [`MalformedReason::Base64`] when an asset's `data` is not strict base64;
/// [`PackError::Oversized`] with `Oversize::Asset` when a decoded asset exceeds its size limit;
/// [`PackError::Catalog`] when the catalog breaks the catalog format.
pub(super) fn parse_manifest(payload: &[u8]) -> Result<Manifest, PackError> {
    let JsonObject(probe) = parse_object::<FormatVersionProbe>(payload)?;
    require_known_format_version(probe.format_version)?;
    let JsonObject(dto) = parse_object::<ManifestDto>(payload)?;
    require_sections(|section| section_present(&dto, section))?;
    decode_assets(dto.assets)?;
    parse_catalog_member(payload)?;
    Ok(Manifest::new(
        PackId::new(dto.id),
        PublisherId::new(dto.publisher),
        Version::new(dto.version),
        api_hosts(dto.api),
        modules(dto.required_modules),
    ))
}

/// Parses `payload` as a JSON object of `T`; any failure is a malformed shape.
fn parse_object<'de, T: Deserialize<'de>>(payload: &'de [u8]) -> Result<JsonObject<T>, PackError> {
    serde_json::from_slice(payload).map_err(|_| PackError::Malformed(MalformedReason::Shape))
}

fn section_present(dto: &ManifestDto, section: Section) -> bool {
    match section {
        Section::Identity => dto.identity.is_some(),
        Section::Catalog => dto.catalog.is_some(),
        Section::Api => dto.api.is_some(),
        Section::Disclaimer => dto.disclaimer.is_some(),
    }
}

/// Decodes every asset's `data` strictly (standard alphabet, canonical padding, no trailing bits),
/// then checks its decoded length against the asset size limit.
fn decode_assets(assets: Option<UniqueNameMap<JsonObject<AssetDto>>>) -> Result<(), PackError> {
    assets
        .into_iter()
        .flat_map(UniqueNameMap::into_values)
        .try_for_each(|JsonObject(asset)| {
            let decoded = STANDARD
                .decode(asset.data)
                .map_err(|_| PackError::Malformed(MalformedReason::Base64))?;
            require_asset_size(decoded.len())
        })
}

// The two sets below are extended from empty: `collect` into a `BTreeSet` sorts first, and that sort makes
// the wasm larger.

fn api_hosts(api: Option<JsonObject<ApiDto>>) -> BTreeSet<ApiHost> {
    let mut hosts = BTreeSet::new();
    hosts.extend(
        api.into_iter()
            .flat_map(|JsonObject(api)| api.hosts)
            .map(ApiHost::new),
    );
    hosts
}

fn modules(required_modules: Option<Vec<String>>) -> BTreeSet<ModuleId> {
    let mut modules = BTreeSet::new();
    modules.extend(required_modules.into_iter().flatten().map(ModuleId::new));
    modules
}
