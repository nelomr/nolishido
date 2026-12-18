// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure trust-chain rules: no I/O, no clock, no framework.

mod algorithm_id;
mod ed25519_key_policy;
mod envelope;
mod key_id;
mod metadata_kind;
mod pack_id;
mod pae;
mod role_keys;
mod root_metadata;
mod seen_versions_unavailable;
mod timestamp;
mod trust_error;
mod trust_root_id;
mod version;
mod versioned_item;

pub use algorithm_id::AlgorithmId;
pub(crate) use ed25519_key_policy::{KeyDecision, ed25519_key_decision};
pub use envelope::VerifiedEnvelope;
pub(crate) use envelope::{EnvelopeSignature, SignedEnvelope, verify_signatures};
pub use key_id::KeyId;
pub use metadata_kind::MetadataKind;
pub use pack_id::PackId;
pub use pae::pre_authentication_encoding;
pub use role_keys::{RoleKey, RoleKeys};
pub use root_metadata::{Role, VerifiedRoot};
pub(crate) use root_metadata::{UnverifiedRoot, root_payload};
pub use seen_versions_unavailable::SeenVersionsUnavailable;
pub use timestamp::Timestamp;
pub use trust_error::{MalformedReason, TrustError};
pub use trust_root_id::TrustRootId;
pub use version::Version;
pub use versioned_item::VersionedItem;
