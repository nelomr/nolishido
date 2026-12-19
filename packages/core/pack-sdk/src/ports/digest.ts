// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * Computes the digests the pack SDK needs, as the Rust trust crate's `Digest` port
 * (`crates/core/trust/src/ports.rs`): the domain hashes only through it, never through `node:*`.
 */
export interface Digest {
  /** SHA-256 (FIPS 180-4) of `data`: the 32-byte digest. */
  sha256(data: Uint8Array): Uint8Array;
}
