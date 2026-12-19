// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack-authoring requirements "Same outcome on both signature adapters" and "Wycheproof outcome
//! mapping" (G94, G95), native half: every pinned Wycheproof Ed25519 and ML-DSA-65 vector of
//! `third_party/wycheproof/` is mapped into one test-vector type (design.md "Pack SDK and golden
//! vectors" Mapping) and run by one generic runner through `verify_signature` with the `aws-lc-rs`
//! adapters. The TypeScript half is `packages/core/pack-sdk/tests/wycheproof_vectors.test.ts`.

// The runner uses the `aws-lc-rs` adapters and reads files, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod lowercase_hex;
mod native_runner;
mod recorded_outcomes;
mod test_vector;
mod wycheproof_files;
mod wycheproof_vectors;
