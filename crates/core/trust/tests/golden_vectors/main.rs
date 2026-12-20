// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Golden vectors under `tests/golden/`, read as data by one runner per vector kind.

// The key id and root id runners compute with `AwsLcSha256`, which wasm32 builds do not have.
#[cfg(not(target_arch = "wasm32"))]
mod fake_signature_algorithm;
#[cfg(not(target_arch = "wasm32"))]
mod key_id_vectors;
mod lowercase_hex;
mod pae_vectors;
#[cfg(not(target_arch = "wasm32"))]
mod root_id_vectors;
// The signed envelope runner verifies with `AwsLcEd25519` and `AwsLcMlDsa65`.
#[cfg(not(target_arch = "wasm32"))]
mod signed_envelope_vectors;
