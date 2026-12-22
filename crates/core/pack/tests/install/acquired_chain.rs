// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The acquired trust metadata of one install, built from the parts an install pipeline scenario
//! changes (the list of trust roots, the acquired publishers list and the acquired registry index),
//! by default the valid chain whose registry index lists a given entry; the install of an
//! envelope against it with a given seen-versions store and recorded publisher; and the Nolishido
//! root id, computed on its own.

use std::collections::BTreeSet;

use nolishido_pack::{
    InstallMetadata, InstallPorts, InstallRequest, InstalledPack, PackError, install,
};
use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AwsLcSha256, InMemorySeenVersions, ModuleId,
    PackId, PublisherId, SeenVersions, TrustError, TrustRootId, TrustRoots,
};

use crate::publishers_list_payload::{
    acquired_list, publishers_list_text, publishers_list_text_of,
};
use crate::registry_index_payload::{ListedPack, acquired_index, registry_index_text};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;

/// The list of trust roots and the acquired publishers list and registry index an install checks
/// against.
pub struct AcquiredChain {
    trust_roots: TrustRoots,
    publishers_list: AcquiredPublishersList,
    registry_index: AcquiredRegistryIndex,
}

impl AcquiredChain {
    /// The chain of the given parts, as a scenario builds them.
    pub fn new(
        trust_roots: TrustRoots,
        publishers_list: AcquiredPublishersList,
        registry_index: AcquiredRegistryIndex,
    ) -> Self {
        Self {
            trust_roots,
            publishers_list,
            registry_index,
        }
    }

    /// The Nolishido root as the only trust root, the publishers list of payload `list_text` and
    /// the registry index of payload `index_text(list_text)`, which pins that list; both signed by
    /// the Nolishido root's roles and acquired.
    pub fn nolishido(
        list_text: &str,
        index_text: impl FnOnce(&str) -> String,
    ) -> Result<Self, TrustError> {
        let roles = NolishidoRoles::seeded();
        let trust_roots = roles.trust_roots()?;
        let root = trust_roots.primary().root();
        let publishers_list = acquired_list(&roles.publishers, root, list_text)?;
        let registry_index = acquired_index(
            &roles.registry,
            root,
            &publishers_list,
            &index_text(list_text),
        )?;
        Ok(Self::new(trust_roots, publishers_list, registry_index))
    }

    /// The valid chain whose registry index lists `pack` with its id, version, byte length and
    /// SHA-256.
    pub fn listing(pack: &ListedPack<'_>) -> Result<Self, TrustError> {
        Self::nolishido(&publishers_list_text(), |list_text| {
            registry_index_text(list_text, pack)
        })
    }

    /// Installs `envelope` requested as the sample pack id, with the sample module built in, no
    /// accepted record, no publisher recorded, both fake algorithms, the real SHA-256 and
    /// `seen_versions`.
    pub fn install(
        &self,
        envelope: &str,
        seen_versions: &dyn SeenVersions,
    ) -> Result<InstalledPack, PackError> {
        self.install_recorded(envelope, seen_versions, None)
    }

    /// Installs `envelope` as `install` does, with the publisher recorded for the sample pack.
    pub fn install_recorded(
        &self,
        envelope: &str,
        seen_versions: &dyn SeenVersions,
        recorded_publisher: Option<&PublisherId>,
    ) -> Result<InstalledPack, PackError> {
        let built_in_modules = BTreeSet::from([ModuleId::new(SAMPLE_MODULE.to_owned())]);
        let request = InstallRequest::new(
            PackId::new(SAMPLE_PACK_ID.to_owned()),
            envelope.as_bytes(),
            &built_in_modules,
            None,
            recorded_publisher,
        );
        let metadata = InstallMetadata::new(
            &self.trust_roots,
            &self.publishers_list,
            &self.registry_index,
        );
        with_fake_algorithms(|algorithms| {
            let ports = InstallPorts::new(algorithms, &AwsLcSha256, seen_versions);
            install(&request, &metadata, &ports)
        })
    }
}

/// The code of the refusal when `envelope`, listed as the sample pack, is installed and the only
/// publisher listed is `publisher`, with the keys of the sample publisher and `api_host` as its only
/// allowed API host; `Ok` when it is accepted. The outer error is a fixture failure.
pub fn installed_from(
    publisher: &str,
    api_host: &str,
    envelope: &str,
) -> Result<Result<(), String>, TrustError> {
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope,
    };
    let list_text = publishers_list_text_of(publisher, api_host);
    let chain = AcquiredChain::nolishido(&list_text, |text| registry_index_text(text, &pack))?;
    Ok(chain
        .install(envelope, &InMemorySeenVersions::default())
        .map(|_| ())
        .map_err(|error| error.code()))
}

/// The trust root id of the Nolishido root of the scenarios, from its root metadata verified on
/// its own, independently of any install.
pub fn nolishido_root_id() -> Result<TrustRootId, TrustError> {
    NolishidoRoles::seeded()
        .trust_roots()
        .map(|trust_roots| trust_roots.primary().root().id().clone())
}
