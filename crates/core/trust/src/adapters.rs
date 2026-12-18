// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters of the ports: native crypto, host crypto and in-memory records.

#[cfg(not(target_arch = "wasm32"))]
mod aws_lc_ed25519;
#[cfg(not(target_arch = "wasm32"))]
mod aws_lc_ml_dsa_65;
mod envelope_json;
mod envelope_verification;
mod json_object;
mod root_metadata_json;
mod root_verification;

#[cfg(not(target_arch = "wasm32"))]
pub use aws_lc_ed25519::AwsLcEd25519;
#[cfg(not(target_arch = "wasm32"))]
pub use aws_lc_ml_dsa_65::AwsLcMlDsa65;
pub use envelope_verification::verify_envelope;
pub use root_verification::verify_root;
