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
mod full_pack_id;
mod full_publisher_id;
mod hidden_character;
mod https_url;
mod key_id;
mod lowercase_hex;
mod metadata_kind;
mod minimum_versions;
mod module_id;
mod pack_id;
mod pae;
mod publisher_id;
mod publishers_list;
mod registry_index;
mod review_policy;
mod role_keys;
mod role_payload_type;
mod role_scope_policy;
mod root_metadata;
mod seen_versions_unavailable;
mod signature_check;
mod timestamp;
mod trust_error;
mod trust_root_id;
mod trust_root_id_error;
mod trust_roots;
mod unique_ids;
mod version;
mod versioned_item;

pub use acquisition_gate::{AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext};
pub use algorithm_id::AlgorithmId;
pub use api_host::ApiHost;
pub use digest_unavailable::DigestUnavailable;
pub(crate) use ed25519_key_policy::{KeyDecision, ed25519_key_decision};
pub(crate) use envelope::{EnvelopeSignature, verify_signatures};
pub use envelope::{SignedEnvelope, VerifiedEnvelope};
pub use full_pack_id::FullPackId;
pub use full_publisher_id::FullPublisherId;
pub use hidden_character::is_hidden_character;
pub use https_url::HttpsUrl;
pub use key_id::KeyId;
pub use lowercase_hex::{lowercase_hex, sha256_from_lowercase_hex};
pub use metadata_kind::MetadataKind;
pub use minimum_versions::MinimumVersions;
pub use module_id::ModuleId;
pub use pack_id::PackId;
pub use pae::pre_authentication_encoding;
pub use publisher_id::PublisherId;
pub(crate) use publishers_list::PublishersListContent;
pub use publishers_list::{Publisher, VerifiedPublishersList};
pub use registry_index::{PackEntry, VerifiedRegistryIndex};
pub(crate) use registry_index::{PublishersListPin, RegistryIndexContent};
pub use review_policy::{Acceptance, AcceptedPack, Review, review};
pub use role_keys::{RoleKey, RoleKeys};
pub(crate) use role_payload_type::{of_reserved_payload_type, reserved_payload_type};
#[cfg(feature = "third-party-roots")]
pub(crate) use role_scope_policy::require_role_in_scope;
pub use root_metadata::{Role, VerifiedRoot};
pub(crate) use root_metadata::{UnverifiedRoot, root_payload, threshold_reachable};
pub use seen_versions_unavailable::SeenVersionsUnavailable;
pub use signature_check::verify_signature;
pub use timestamp::Timestamp;
pub use trust_error::{MalformedReason, TrustError};
pub use trust_root_id::TrustRootId;
pub use trust_root_id_error::TrustRootIdError;
pub(crate) use trust_roots::require_kind_rules;
pub use trust_roots::{RootKind, TrustRoot, TrustRoots};
#[cfg(feature = "third-party-roots")]
pub(crate) use trust_roots::{
    require_confirmed_fingerprint, require_named_roles_in_scope, require_registry_url,
};
pub(crate) use unique_ids::by_unique_id;
pub use version::Version;
pub use versioned_item::VersionedItem;
