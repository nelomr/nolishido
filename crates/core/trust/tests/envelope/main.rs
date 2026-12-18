// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signed-envelope scenarios, verified through `verify_envelope` with one role key and threshold
//! 1: with the fake signature algorithms, and on native targets with the `aws-lc-rs` adapters and
//! real keys generated at test time.

mod dsse_pae;
mod envelope_shape;
mod fake_signature_algorithm;
#[cfg(not(target_arch = "wasm32"))]
mod generated_hybrid_key;
#[cfg(not(target_arch = "wasm32"))]
mod hybrid_signature_per_key;
mod keys_of_the_role;
mod one_key_role;
mod role_threshold;
mod signatures_cover_type_and_payload;
mod signing_key;
mod small_order_ed25519_keys;
mod spy_signature_algorithm;
mod unknown_algorithm;
mod unknown_envelope_members;
