// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters of the ports: native crypto, host crypto and in-memory records.

#[cfg(not(target_arch = "wasm32"))]
mod aws_lc_ed25519;
#[cfg(not(target_arch = "wasm32"))]
mod aws_lc_ml_dsa_65;
#[cfg(not(target_arch = "wasm32"))]
mod aws_lc_sha256;
mod envelope_json;
mod envelope_verification;
mod in_memory_seen_versions;
mod json_object;
mod publishers_list_json;
mod publishers_list_verification;
mod registry_index_json;
mod registry_index_verification;
mod root_metadata_json;
mod root_verification;
mod third_party_import;
mod trust_root_rotation;
mod trust_root_verification;

#[cfg(not(target_arch = "wasm32"))]
pub use aws_lc_ed25519::AwsLcEd25519;
#[cfg(not(target_arch = "wasm32"))]
pub use aws_lc_ml_dsa_65::AwsLcMlDsa65;
#[cfg(not(target_arch = "wasm32"))]
pub use aws_lc_sha256::AwsLcSha256;
pub use envelope_json::parse_envelope;
pub use envelope_verification::verify_envelope;
pub use in_memory_seen_versions::InMemorySeenVersions;
pub use json_object::JsonObject;
pub use publishers_list_verification::verify_publishers_list;
pub use registry_index_verification::verify_registry_index;
pub use root_verification::verify_root;
