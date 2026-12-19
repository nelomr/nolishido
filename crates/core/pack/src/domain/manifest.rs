// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{ApiHost, ModuleId, PackId, PublisherId, Version};

use super::{PackError, Section};

/// The only `format_version` this build knows.
const KNOWN_FORMAT_VERSION: u64 = 1;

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
        .map_or(Ok(()), |section| Err(PackError::MissingSection(section)))
}

/// The members of a pack manifest the install reads: its bare ids, its version, the API hosts it
/// names and the modules it requires.
#[derive(Debug)]
pub(crate) struct Manifest {
    id: PackId,
    publisher: PublisherId,
    version: Version,
    api_hosts: BTreeSet<ApiHost>,
    modules: BTreeSet<ModuleId>,
}

impl Manifest {
    pub(crate) fn new(
        id: PackId,
        publisher: PublisherId,
        version: Version,
        api_hosts: BTreeSet<ApiHost>,
        modules: BTreeSet<ModuleId>,
    ) -> Self {
        Self {
            id,
            publisher,
            version,
            api_hosts,
            modules,
        }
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

    /// The hosts of the `api` section.
    pub(crate) fn api_hosts(&self) -> &BTreeSet<ApiHost> {
        &self.api_hosts
    }

    /// The `required_modules`, empty when absent.
    pub(crate) fn modules(&self) -> &BTreeSet<ModuleId> {
        &self.modules
    }
}
