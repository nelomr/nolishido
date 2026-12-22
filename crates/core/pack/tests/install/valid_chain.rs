// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The valid chain: the list of trust roots holding only the Nolishido root, the publishers
//! list listing the sample publisher and the registry index listing a given envelope under the
//! sample pack id and version with its size and hash, all acquired; and the install of that
//! envelope against them, so a scenario changes only what it breaks and later pipeline stages never
//! change its outcome.

use std::collections::BTreeSet;

use nolishido_pack::{
    InstallMetadata, InstallPorts, InstallRequest, InstalledPack, PackError, install,
};
use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AwsLcSha256, InMemorySeenVersions, ModuleId,
    PackId, TrustError, TrustRoots,
};

use crate::publishers_list_payload::{acquired_list, publishers_list_text};
use crate::registry_index_payload::{ListedPack, acquired_index, registry_index_text};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;

/// The acquired trust metadata an install of the sample pack checks against.
pub struct ValidChain {
    trust_roots: TrustRoots,
    publishers_list: AcquiredPublishersList,
    registry_index: AcquiredRegistryIndex,
}

impl ValidChain {
    /// The valid chain whose registry index lists `envelope` under the sample pack id and version,
    /// with its byte length and SHA-256.
    pub fn listing(envelope: &str) -> Result<Self, TrustError> {
        let roles = NolishidoRoles::seeded();
        let trust_roots = roles.trust_roots()?;
        let root = trust_roots.primary().root();
        let list_text = publishers_list_text();
        let publishers_list = acquired_list(&roles.publishers, root, &list_text)?;
        let pack = ListedPack {
            id: SAMPLE_PACK_ID,
            version: SAMPLE_PACK_VERSION,
            envelope,
        };
        let index_text = registry_index_text(&list_text, &pack);
        let registry_index = acquired_index(&roles.registry, root, &publishers_list, &index_text)?;
        Ok(Self {
            trust_roots,
            publishers_list,
            registry_index,
        })
    }

    /// Installs `envelope` requested as the sample pack id, with the sample module built in, no
    /// accepted record, no publisher recorded, both fake algorithms, the real SHA-256 and no pack
    /// version seen.
    pub fn install(&self, envelope: &str) -> Result<InstalledPack, PackError> {
        self.install_built_with(SAMPLE_MODULE, envelope)
    }

    /// Installs `envelope` as `install` does, with `module` as the only module built in.
    pub fn install_built_with(
        &self,
        module: &str,
        envelope: &str,
    ) -> Result<InstalledPack, PackError> {
        let built_in_modules = BTreeSet::from([ModuleId::new(module.to_owned())]);
        let request = InstallRequest::new(
            PackId::new(SAMPLE_PACK_ID.to_owned()),
            envelope.as_bytes(),
            &built_in_modules,
            None,
            None,
        );
        let metadata = InstallMetadata::new(
            &self.trust_roots,
            &self.publishers_list,
            &self.registry_index,
        );
        let no_version_seen = InMemorySeenVersions::default();
        with_fake_algorithms(|algorithms| {
            let ports = InstallPorts::new(algorithms, &AwsLcSha256, &no_version_seen);
            install(&request, &metadata, &ports)
        })
    }
}

/// The code of the refusal when `envelope`, listed in the valid chain, is installed; `Ok` when it is
/// accepted. The outer error is a fixture failure.
pub fn installed(envelope: &str) -> Result<Result<(), String>, TrustError> {
    let chain = ValidChain::listing(envelope)?;
    Ok(chain
        .install(envelope)
        .map(|_| ())
        .map_err(|error| error.code()))
}
