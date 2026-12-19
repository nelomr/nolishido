// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * The host contract of the wasm verifier (design.md "Spike result and fallback (option B)" Host
 * contract, G89): one object the caller passes into each call, answering each check synchronously.
 * Only a primitive boolean `true` is a valid signature and only a `Uint8Array` of exactly 32 bytes is a
 * digest; a host that throws or answers anything else fails closed.
 */
export interface Host {
  /** Whether `signature` is a valid Ed25519 (RFC 8032) signature of `message` under the raw `publicKey`. */
  verifyEd25519(publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array): boolean;
  /**
   * Whether `signature` is a valid ML-DSA-65 (FIPS 204, empty context) signature of `message` under the
   * raw `publicKey`.
   */
  verifyMlDsa65(publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array): boolean;
  /** SHA-256 (FIPS 180-4) of `data`: the 32-byte digest. */
  sha256(data: Uint8Array): Uint8Array;
}
