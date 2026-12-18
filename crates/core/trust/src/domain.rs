// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure trust-chain rules: no I/O, no clock, no framework.

mod acquisition_gate;
mod algorithm_id;
mod api_host;
mod digest_unavailable;
mod ed25519_key_policy;
mod envelope;
mod key_id;
mod metadata_kind;
mod minimum_versions;
mod pack_id;
mod pae;
mod publisher_id;
mod publishers_list;
mod registry_index;
mod role_keys;
mod root_metadata;
mod seen_versions_unavailable;
mod timestamp;
mod trust_error;
mod trust_root_id;
mod unique_ids;
mod version;
mod versioned_item;

pub use acquisition_gate::{AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext};
pub use algorithm_id::AlgorithmId;
pub use api_host::ApiHost;
pub use digest_unavailable::DigestUnavailable;
pub(crate) use ed25519_key_policy::{KeyDecision, ed25519_key_decision};
pub use envelope::VerifiedEnvelope;
pub(crate) use envelope::{EnvelopeSignature, SignedEnvelope, verify_signatures};
pub use key_id::KeyId;
pub use metadata_kind::MetadataKind;
pub use minimum_versions::MinimumVersions;
pub use pack_id::PackId;
pub use pae::pre_authentication_encoding;
pub use publisher_id::PublisherId;
pub use publishers_list::{Publisher, VerifiedPublishersList};
pub(crate) use publishers_list::{UnverifiedPublishersList, publishers_list_payload};
pub use registry_index::{PackEntry, VerifiedRegistryIndex};
pub(crate) use registry_index::{
    PublishersListPin, UnverifiedRegistryIndex, registry_index_payload,
};
pub use role_keys::{RoleKey, RoleKeys};
pub use root_metadata::{Role, VerifiedRoot};
pub(crate) use root_metadata::{UnverifiedRoot, root_payload, threshold_reachable};
pub use seen_versions_unavailable::SeenVersionsUnavailable;
pub use timestamp::Timestamp;
pub use trust_error::{MalformedReason, TrustError};
pub use trust_root_id::TrustRootId;
pub(crate) use unique_ids::by_unique_id;
pub use version::Version;
pub use versioned_item::VersionedItem;
