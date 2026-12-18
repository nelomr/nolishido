// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Trust chain facade: signed metadata verification, trust roots and anti-rollback.

mod adapters;
mod domain;
mod ports;

#[cfg(not(target_arch = "wasm32"))]
pub use adapters::{AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256};
pub use adapters::{
    InMemorySeenVersions, verify_envelope, verify_publishers_list, verify_registry_index,
    verify_root,
};
pub use domain::{
    AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext, AlgorithmId, ApiHost,
    DigestUnavailable, KeyId, MalformedReason, MetadataKind, MinimumVersions, PackEntry, PackId,
    Publisher, PublisherId, Role, RoleKey, RoleKeys, SeenVersionsUnavailable, Timestamp,
    TrustError, TrustRootId, VerifiedEnvelope, VerifiedPublishersList, VerifiedRegistryIndex,
    VerifiedRoot, Version, VersionedItem, pre_authentication_encoding,
};
pub use ports::{Clock, Digest, SeenVersions, SignatureAlgorithm};
