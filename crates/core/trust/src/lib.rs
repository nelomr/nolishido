// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Trust chain facade: signed metadata verification, trust roots and anti-rollback.

mod adapters;
mod domain;
mod ports;

#[cfg(not(target_arch = "wasm32"))]
pub use adapters::{AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256};
#[cfg(target_arch = "wasm32")]
pub use adapters::{Host, HostEd25519, HostMlDsa65, HostSha256};
pub use adapters::{
    HostAnswer, InMemorySeenVersions, JsonObject, host_digest, host_signature_is_valid,
    parse_envelope, verify_envelope, verify_publishers_list, verify_registry_index, verify_root,
};
pub use domain::{
    Acceptance, AcceptedPack, AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext,
    AlgorithmId, ApiHost, DigestUnavailable, FullPackId, FullPublisherId, HttpsUrl, KeyId,
    MalformedReason, MetadataKind, MinimumVersions, ModuleId, PackEntry, PackId, Publisher,
    PublisherId, Review, Role, RoleKey, RoleKeys, RootKind, SeenVersionsUnavailable,
    SignedEnvelope, Timestamp, TrustError, TrustRoot, TrustRootId, TrustRootIdError, TrustRoots,
    VerifiedEnvelope, VerifiedPublishersList, VerifiedRegistryIndex, VerifiedRoot, Version,
    VersionedItem, is_hidden_character, lowercase_hex, pre_authentication_encoding, review,
    sha256_from_lowercase_hex, verify_signature,
};
pub use ports::{Clock, Digest, SeenVersions, SignatureAlgorithm};
