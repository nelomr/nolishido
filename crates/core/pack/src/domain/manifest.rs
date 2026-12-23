// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{ApiHost, ModuleId, PackId, PublisherId, Version};

use super::catalog::{holds_exactly, is_id};
use super::host_name::is_host_name;
use super::media_type::is_asset_media_type;
use super::shown_text::{is_legal_text, is_pack_name};
use super::{Catalog, LanguageText, MemberFault, PackError, Section};

/// The only `format_version` this build knows.
const KNOWN_FORMAT_VERSION: u64 = 1;

/// The highest version of a pack: 2^53 - 1, the last integer every JSON reader keeps exact (RFC 7493
/// section 2.2).
const HIGHEST_VERSION: u64 = 9_007_199_254_740_991;

/// The required sections, in the order their presence is checked.
const REQUIRED_SECTIONS: [Section; 4] = [
    Section::Identity,
    Section::Catalog,
    Section::Api,
    Section::Disclaimer,
];

/// Accepts the manifest's `format_version` only when this build knows it.
///
/// # Errors
///
/// [`PackError::UnknownFormatVersion`] for any other value than the known one.
pub(crate) fn require_known_format_version(format_version: u64) -> Result<(), PackError> {
    if format_version == KNOWN_FORMAT_VERSION {
        Ok(())
    } else {
        Err(PackError::UnknownFormatVersion)
    }
}

/// Accepts the manifest only when every required section is present, as `is_present` answers.
///
/// # Errors
///
/// [`PackError::MissingSection`] with the first missing section, in the order `identity`,
/// `catalog`, `api`, `disclaimer`.
pub(crate) fn require_sections(is_present: impl Fn(Section) -> bool) -> Result<(), PackError> {
    REQUIRED_SECTIONS
        .into_iter()
        .find(|section| !is_present(*section))
        .map_or(Ok(()), |section| Err(PackError::MissingSection { section }))
}

/// The members of a pack manifest that have a rule, as read and not checked yet.
#[derive(Debug)]
pub(crate) struct ManifestParts {
    pub(crate) id: String,
    pub(crate) publisher: String,
    pub(crate) version: u64,
    pub(crate) name: LanguageText,
    pub(crate) api_hosts: Vec<String>,
    pub(crate) disclaimer: LanguageText,
    pub(crate) required_modules: Vec<String>,
    /// The name and the media type of each asset, in name order.
    pub(crate) assets: Vec<(String, String)>,
}

/// The members of a pack manifest the install and a loaded pack read: its bare ids, its version, its
/// name and legal text, the API host it names and the modules it requires.
#[derive(Debug)]
pub(crate) struct Manifest {
    id: PackId,
    publisher: PublisherId,
    version: Version,
    name: LanguageText,
    legal_text: LanguageText,
    api_host: ApiHost,
    modules: BTreeSet<ModuleId>,
}

impl Manifest {
    /// The manifest of `parts`, each checked against its rule. The name and the legal text have the
    /// languages of `catalog`, the catalog of the same pack.
    ///
    /// # Errors
    ///
    /// [`PackError::Member`] with a rule that is broken.
    pub(crate) fn new(parts: ManifestParts, catalog: &Catalog) -> Result<Self, PackError> {
        require_member_rules(&parts, &catalog.parts().languages)?;
        Ok(Self {
            id: PackId::new(parts.id),
            publisher: PublisherId::new(parts.publisher),
            version: Version::new(parts.version),
            name: parts.name,
            legal_text: parts.disclaimer,
            api_host: one_api_host(parts.api_hosts)?,
            modules: module_set(parts.required_modules),
        })
    }

    /// The bare pack id.
    pub(crate) fn id(&self) -> &PackId {
        &self.id
    }

    /// The bare publisher id.
    pub(crate) fn publisher(&self) -> &PublisherId {
        &self.publisher
    }

    /// The pack version.
    pub(crate) fn version(&self) -> Version {
        self.version
    }

    /// The name of the pack in `language`, spelled as the catalog spells it.
    pub(crate) fn name(&self, language: &str) -> Option<&str> {
        self.name.get(language).map(String::as_str)
    }

    /// The legal text of the pack in `language`, spelled as the catalog spells it.
    pub(crate) fn legal_text(&self, language: &str) -> Option<&str> {
        self.legal_text.get(language).map(String::as_str)
    }

    /// The one host of the `api` section.
    pub(crate) fn api_host(&self) -> &ApiHost {
        &self.api_host
    }

    /// The `required_modules`, empty when absent.
    pub(crate) fn modules(&self) -> &BTreeSet<ModuleId> {
        &self.modules
    }
}

/// Accepts `parts` when every member but the API hosts follows its rule, with texts in exactly
/// `languages`.
///
/// # Errors
///
/// [`PackError::Member`] with a rule that is broken.
fn require_member_rules(parts: &ManifestParts, languages: &[String]) -> Result<(), PackError> {
    let is_in_range = (1..=HIGHEST_VERSION).contains(&parts.version);
    require_rule(is_id(&parts.id), MemberFault::Id)?;
    require_rule(is_id(&parts.publisher), MemberFault::Publisher)?;
    require_rule(is_in_range, MemberFault::Version)?;
    require_rule(
        holds_exactly(&parts.name, languages),
        MemberFault::NameLanguages,
    )?;
    require_rule(
        parts.name.values().all(|name| is_pack_name(name)),
        MemberFault::Name,
    )?;
    require_rule(
        holds_exactly(&parts.disclaimer, languages),
        MemberFault::DisclaimerLanguages,
    )?;
    require_rule(
        parts.disclaimer.values().all(|text| is_legal_text(text)),
        MemberFault::Disclaimer,
    )?;
    require_rule(
        parts.required_modules.iter().all(|module| is_id(module)),
        MemberFault::RequiredModule,
    )?;
    require_rule(
        parts.assets.iter().all(|(name, _)| is_id(name)),
        MemberFault::AssetName,
    )?;
    require_rule(
        parts
            .assets
            .iter()
            .all(|(_, media_type)| is_asset_media_type(media_type)),
        MemberFault::AssetMediaType,
    )
}

/// The one host that `hosts` names, with equal ones counted once.
///
/// # Errors
///
/// [`PackError::Member`] with [`MemberFault::ApiHost`] when `hosts` names none or several, or a text that
/// is no host name.
fn one_api_host(hosts: Vec<String>) -> Result<ApiHost, PackError> {
    let mut hosts = hosts.into_iter();
    hosts
        .next()
        .filter(|host| is_host_name(host) && hosts.all(|other| other == *host))
        .map(ApiHost::new)
        .ok_or(PackError::Member {
            fault: MemberFault::ApiHost,
        })
}

/// Accepts a member whose rule `holds`.
///
/// # Errors
///
/// [`PackError::Member`] with `fault` when it does not.
fn require_rule(holds: bool, fault: MemberFault) -> Result<(), PackError> {
    if holds {
        Ok(())
    } else {
        Err(PackError::Member { fault })
    }
}

/// The set of the modules `ids`. It is extended from empty: `collect` into a `BTreeSet` sorts first, and
/// that sort makes the wasm larger.
fn module_set(ids: Vec<String>) -> BTreeSet<ModuleId> {
    let mut modules = BTreeSet::new();
    modules.extend(ids.into_iter().map(ModuleId::new));
    modules
}
