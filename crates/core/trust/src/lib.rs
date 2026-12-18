// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Trust chain facade: signed metadata verification, trust roots and anti-rollback.

mod adapters;
mod domain;
mod ports;

#[cfg(not(target_arch = "wasm32"))]
pub use adapters::{AwsLcEd25519, AwsLcMlDsa65};
pub use adapters::{verify_envelope, verify_root};
pub use domain::{
    AlgorithmId, KeyId, MalformedReason, MetadataKind, PackId, Role, RoleKey, RoleKeys,
    SeenVersionsUnavailable, Timestamp, TrustError, TrustRootId, VerifiedEnvelope, VerifiedRoot,
    Version, VersionedItem, pre_authentication_encoding,
};
pub use ports::{Clock, SeenVersions, SignatureAlgorithm};
