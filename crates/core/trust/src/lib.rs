// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Trust chain facade: signed metadata verification, trust roots and anti-rollback.

mod adapters;
mod domain;
mod ports;

pub use adapters::verify_envelope;
pub use domain::{
    AlgorithmId, KeyId, MalformedReason, MetadataKind, PackId, RoleKey, RoleKeys,
    SeenVersionsUnavailable, Timestamp, TrustError, TrustRootId, VerifiedEnvelope, Version,
    VersionedItem, pre_authentication_encoding,
};
pub use ports::{Clock, SeenVersions, SignatureAlgorithm};
