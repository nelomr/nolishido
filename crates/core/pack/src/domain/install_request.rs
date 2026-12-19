// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{
    AcceptedPack, AcquiredPublishersList, AcquiredRegistryIndex, Digest, ModuleId, PackId,
    SeenVersions, SignatureAlgorithm, TrustRoots,
};

/// What the caller asks to install: the requested pack id, its envelope bytes, the modules built
/// into this build and the user's accepted record for the pack, if any.
pub struct InstallRequest<'a> {
    pack: PackId,
    envelope: &'a [u8],
    built_in_modules: &'a BTreeSet<ModuleId>,
    accepted: Option<&'a AcceptedPack>,
}

impl<'a> InstallRequest<'a> {
    /// The request to install the pack `pack` from `envelope`, given the `built_in_modules` and
    /// the `accepted` record.
    #[must_use]
    pub fn new(
        pack: PackId,
        envelope: &'a [u8],
        built_in_modules: &'a BTreeSet<ModuleId>,
        accepted: Option<&'a AcceptedPack>,
    ) -> Self {
        Self {
            pack,
            envelope,
            built_in_modules,
            accepted,
        }
    }

    /// The requested pack id.
    pub(crate) fn pack(&self) -> &PackId {
        &self.pack
    }

    /// The pack envelope bytes.
    pub(crate) fn envelope(&self) -> &'a [u8] {
        self.envelope
    }

    /// The modules built into this build.
    pub(crate) fn built_in_modules(&self) -> &'a BTreeSet<ModuleId> {
        self.built_in_modules
    }

    /// The user's accepted record for the pack, if any.
    pub(crate) fn accepted(&self) -> Option<&'a AcceptedPack> {
        self.accepted
    }
}

/// The trust metadata an install checks against, already acquired by the caller through the trust
/// acquisition gate.
pub struct InstallMetadata<'a> {
    trust_roots: &'a TrustRoots,
    publishers_list: &'a AcquiredPublishersList,
    registry_index: &'a AcquiredRegistryIndex,
}

impl<'a> InstallMetadata<'a> {
    /// The list of trust roots and the acquired publishers list and registry index.
    #[must_use]
    pub fn new(
        trust_roots: &'a TrustRoots,
        publishers_list: &'a AcquiredPublishersList,
        registry_index: &'a AcquiredRegistryIndex,
    ) -> Self {
        Self {
            trust_roots,
            publishers_list,
            registry_index,
        }
    }

    /// The list of trust roots.
    pub(crate) fn trust_roots(&self) -> &'a TrustRoots {
        self.trust_roots
    }

    /// The acquired publishers list.
    pub(crate) fn publishers_list(&self) -> &'a AcquiredPublishersList {
        self.publishers_list
    }

    /// The acquired registry index.
    pub(crate) fn registry_index(&self) -> &'a AcquiredRegistryIndex {
        self.registry_index
    }
}

/// The ports an install uses: the signature algorithms of this build, the digest and the versions
/// seen.
pub struct InstallPorts<'a> {
    algorithms: &'a [&'a dyn SignatureAlgorithm],
    digest: &'a dyn Digest,
    seen_versions: &'a dyn SeenVersions,
}

impl<'a> InstallPorts<'a> {
    /// The signature `algorithms`, the `digest` and the `seen_versions` record.
    #[must_use]
    pub fn new(
        algorithms: &'a [&'a dyn SignatureAlgorithm],
        digest: &'a dyn Digest,
        seen_versions: &'a dyn SeenVersions,
    ) -> Self {
        Self {
            algorithms,
            digest,
            seen_versions,
        }
    }

    /// The signature algorithms of this build.
    pub(crate) fn algorithms(&self) -> &'a [&'a dyn SignatureAlgorithm] {
        self.algorithms
    }

    /// The digest port.
    pub(crate) fn digest(&self) -> &'a dyn Digest {
        self.digest
    }

    /// The seen-versions record.
    pub(crate) fn seen_versions(&self) -> &'a dyn SeenVersions {
        self.seen_versions
    }
}
