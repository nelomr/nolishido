// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signed-envelope scenarios, verified through `verify_envelope`. Most scenarios use fake signature
//! algorithms; the native-only modules use the `aws-lc-rs` adapters with keys generated at test
//! time. Covered: envelope shape, unknown members and non-object forms, signatures over type and
//! payload (DSSE PAE), hybrid signatures per key, small-order Ed25519 key policy (checked with a spy
//! port), keys of the role, role threshold with one or several keys, one signature per key and
//! algorithm, unknown algorithms, and an envelope with any one byte replaced, removed or inserted.

mod dsse_pae;
mod envelope_shape;
mod envelope_with_one_byte_changed;
mod fake_signature_algorithm;
#[cfg(not(target_arch = "wasm32"))]
mod generated_hybrid_key;
#[cfg(not(target_arch = "wasm32"))]
mod hybrid_signature_per_key;
mod keys_of_the_role;
mod one_key_role;
mod one_signature_per_key_and_algorithm;
mod role_threshold;
mod signatures_cover_type_and_payload;
mod signing_key;
mod small_order_ed25519_keys;
mod spy_signature_algorithm;
mod unknown_algorithm;
mod unknown_envelope_members;
