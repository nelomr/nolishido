// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * Signs with one private key of one algorithm, as the Rust trust crate's `SignatureAlgorithm` port
 * (`crates/core/trust/src/ports.rs`): one adapter per algorithm. The domain signs only through it,
 * never through `node:*`.
 */
export interface Signer {
  /** The algorithm's wire id in the envelope's `alg` member. */
  readonly id: "ed25519" | "ml-dsa-65";
  /** The raw signature of `message` (Ed25519 RFC 8032, ML-DSA-65 FIPS 204). */
  sign(message: Uint8Array): Uint8Array;
}
