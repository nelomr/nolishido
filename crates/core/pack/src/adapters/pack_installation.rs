// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{FullPackId, PackEntry, Publisher, RootKind, review};

use super::pack_verification::{sha256_of, verified_pack};
use super::publisher_peek::peek_publisher;
use super::seen_pack_versions::{record_pack, seen_pack};
use crate::domain::{
    InstallMetadata, InstallPorts, InstallRequest, InstalledPack, PackError, VerifiedManifest,
    listed_trust_root, require_allowed_host, require_built_in_modules, require_entry,
    require_entry_size, require_manifest_matches, require_not_rolled_back, require_pack_size,
    require_recorded_publisher, require_sha256,
};

/// Installs the requested pack: checks its envelope bytes against the acquired trust metadata and
/// the publisher's keys, in the install order, the rules of the members of its manifest after its
/// catalog, each stage fail closed, then records the version seen, under each key that signed the pack
/// and whoever signed it, and returns the installed pack.
///
/// # Errors
///
/// [`PackError::Oversized`] when the envelope, an asset or the number of values of the manifest exceeds
/// its limit;
/// [`PackError::Trust`] for envelope, trust and port failures (a trust root that is not listed, a
/// publishers list the registry index does not pin, a publisher that is not listed, a signature
/// threshold not met, unavailable digest or seen versions); [`PackError::Revoked`] when the
/// registry index does not list the requested pack id; [`PackError::EntryMismatch`] when the
/// envelope or its manifest differs from the registry entry; [`PackError::Malformed`],
/// [`PackError::UnknownFormatVersion`] and [`PackError::MissingSection`] when the manifest breaks
/// the frozen pack manifest; [`PackError::Catalog`] when its catalog breaks the catalog format;
/// [`PackError::Member`] when one of its members breaks its rule;
/// [`PackError::PublisherChanged`] when the publisher is not the recorded one;
/// [`PackError::PublisherNotRecorded`] when none is recorded and the pack was seen before, unless its
/// version is the highest seen and the highest that a threshold of the publisher's current keys have
/// reached;
/// [`PackError::Rollback`] when the version is lower than the highest that a threshold of those keys
/// have reached;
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
    let verified = verified_pack(request.envelope(), publisher.keys(), ports.algorithms())?;
    require_manifest_matches(request.pack(), entry.version(), &verified)?;
    let full_id = metadata.registry_index().full_id(request.pack());
    let seen = seen_pack(&full_id, publisher.keys(), ports.seen_versions())?;
    require_recorded_publisher(
        request.recorded_publisher(),
        verified.manifest().publisher(),
        verified.manifest().version(),
        &seen,
    )?;
    require_not_rolled_back(verified.manifest().version(), seen.floor)?;
    require_manifest_policies(request, publisher, &verified)?;
    record_pack(&full_id, &verified, ports.seen_versions())?;
    Ok(installed_pack(
        request,
        full_id,
        entry.sha256(),
        kind,
        verified,
    ))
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
    require_sha256(
        entry.sha256(),
        sha256_of(request.envelope(), ports.digest())?,
    )?;
    Ok(entry)
}

/// Steps 9 and 10: the manifest's API host among the publisher's allowed hosts, then its required
/// modules built in.
fn require_manifest_policies(
    request: &InstallRequest<'_>,
    publisher: &Publisher,
    verified: &VerifiedManifest,
) -> Result<(), PackError> {
    let manifest = verified.manifest();
    require_allowed_host(manifest.api_host(), publisher.api_hosts())?;
    require_built_in_modules(manifest.modules(), request.built_in_modules())
}

/// Step 11: the installed pack `full_id`, carrying the `sha256` of its envelope, the review made of
/// the listed root's `kind`, the request's accepted record and the manifest's host and modules, and
/// the manifest.
fn installed_pack(
    request: &InstallRequest<'_>,
    full_id: FullPackId,
    sha256: [u8; 32],
    kind: RootKind,
    verified: VerifiedManifest,
) -> InstalledPack {
    let manifest = verified.into_manifest();
    let review = review(
        kind,
        request.accepted(),
        &BTreeSet::from([manifest.api_host().clone()]),
        manifest.modules(),
    );
    InstalledPack::new(full_id, sha256, review, manifest)
}
