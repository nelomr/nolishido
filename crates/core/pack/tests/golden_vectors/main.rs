// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Golden vectors under `tests/golden/`, read as data by one runner per vector kind: the signed
//! packs of `signed_packs.json`, written by `@nolishido/pack-sdk` and verified here by `verify_pack`,
//! and the refusals of `refusals.json`, refused here by `validate_pack` with the code they record.

// The runners verify with `AwsLcEd25519`, `AwsLcMlDsa65` and `AwsLcSha256`, which wasm32 builds do
// not have.
#![cfg(not(target_arch = "wasm32"))]

mod lowercase_hex;
mod refusal_vectors;
mod signed_pack_vectors;
