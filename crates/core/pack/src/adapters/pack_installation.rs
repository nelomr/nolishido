// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{FullPackId, PackEntry, Publisher, RootKind, TrustError, review};

use super::pack_verification::verify_pack;
use super::publisher_peek::peek_publisher;
use crate::domain::{
    InstallMetadata, InstallPorts, InstallRequest, InstalledPack, PackError, VerifiedPack,
    listed_trust_root, pack_item, require_allowed_hosts, require_built_in_modules, require_entry,
    require_entry_sha256, require_entry_size, require_manifest_matches, require_not_rolled_back,
    require_pack_size,
};

/// Installs the requested pack: checks its envelope bytes against the acquired trust metadata and
/// the publisher's keys, in the install order, each stage fail
/// closed, then records the version seen and returns the installed pack.
///
/// # Errors
///
/// [`PackError::Oversized`] when the envelope or an asset exceeds its size limit;
/// [`PackError::Trust`] for envelope, trust and port failures (a trust root that is not listed, a
/// publishers list the registry index does not pin, a publisher that is not listed, a signature
/// threshold not met, unavailable digest or seen versions); [`PackError::Revoked`] when the
/// registry index does not list the requested pack id; [`PackError::EntryMismatch`] when the
/// envelope or its manifest differs from the registry entry; [`PackError::Malformed`],
/// [`PackError::UnknownFormatVersion`] and [`PackError::MissingSection`] when the manifest breaks
/// the frozen pack manifest; [`PackError::Catalog`] when its catalog breaks the catalog format;
/// [`PackError::Rollback`] when the version is lower than the highest seen;
/// [`PackError::ApiHostNotAllowed`] and [`PackError::ModuleNotBuiltIn`] when the manifest names a
/// host its publisher does not allow or a module that is not built in.
pub fn install(
    request: &InstallRequest<'_>,
    metadata: &InstallMetadata<'_>,
    ports: &InstallPorts<'_>,
) -> Result<InstalledPack, PackError> {
    require_pack_size(request.envelope().len())?;
    let kind = require_listed_pinned_pair(metadata, ports)?;
    let entry = require_matching_entry(request, metadata, ports)?;
    let publisher = metadata
        .publishers_list()
        .require_publisher(&peek_publisher(request.envelope())?)?;
    let verified = verify_pack(request.envelope(), publisher.keys(), ports.algorithms())?;
    require_manifest_matches(request.pack(), entry, verified.id(), verified.version())?;
    let full_id = metadata.registry_index().full_id(request.pack());
    let item = pack_item(&full_id);
    let highest = ports
        .seen_versions()
        .highest(&item)
        .map_err(TrustError::from)?;
    require_not_rolled_back(verified.version(), highest)?;
    require_manifest_policies(request, publisher, &verified)?;
    let installed = installed_pack(request, full_id, kind, &verified);
    ports
        .seen_versions()
        .record(&item, installed.version())
        .map_err(TrustError::from)?;
    Ok(installed)
}

/// Steps 1a and 1b: the trust root listed for the registry index's trust root id, then the
/// publishers list that index pinned; returns the listed root's kind.
fn require_listed_pinned_pair(
    metadata: &InstallMetadata<'_>,
    ports: &InstallPorts<'_>,
) -> Result<RootKind, PackError> {
    let registry_index = metadata.registry_index();
    let listed = listed_trust_root(metadata.trust_roots(), registry_index.root_id())?;
    registry_index.require_pinned_list(metadata.publishers_list(), ports.digest())?;
    Ok(listed.kind())
}

/// Steps 2 and 3: the registry entry of the requested pack id, then the envelope's size and
/// SHA-256, computed through the digest port, against it.
fn require_matching_entry<'a>(
    request: &InstallRequest<'_>,
    metadata: &InstallMetadata<'a>,
    ports: &InstallPorts<'_>,
) -> Result<&'a PackEntry, PackError> {
    let entry = require_entry(metadata.registry_index().pack(request.pack()))?;
    require_entry_size(entry, request.envelope().len())?;
    let sha256 = ports
        .digest()
        .sha256(request.envelope())
        .map_err(|_| TrustError::DigestUnavailable)?;
    require_entry_sha256(entry, sha256)?;
    Ok(entry)
}

/// Steps 9 and 10: the manifest's API hosts within the publisher's allowed hosts, then its required
/// modules built in.
fn require_manifest_policies(
    request: &InstallRequest<'_>,
    publisher: &Publisher,
    verified: &VerifiedPack,
) -> Result<(), PackError> {
    let manifest = verified.manifest();
    require_allowed_hosts(manifest.api_hosts(), publisher.api_hosts())?;
    require_built_in_modules(manifest.modules(), request.built_in_modules())
}

/// Step 11: the installed pack `full_id`, carrying the review of the listed root's `kind`, the
/// request's accepted record and the manifest's hosts and modules.
fn installed_pack(
    request: &InstallRequest<'_>,
    full_id: FullPackId,
    kind: RootKind,
    verified: &VerifiedPack,
) -> InstalledPack {
    let manifest = verified.manifest();
    let review = review(
        kind,
        request.accepted(),
        manifest.api_hosts(),
        manifest.modules(),
    );
    InstalledPack::new(
        full_id,
        manifest.version(),
        review,
        manifest.api_hosts().clone(),
        manifest.modules().clone(),
    )
}
