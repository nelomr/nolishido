// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { createPublicKey, sign, type KeyObject } from "node:crypto";

import type { Signer } from "../ports/signer.ts";

/**
 * One publisher key: its node:crypto Ed25519 and ML-DSA-65 private keys. The SDK never stores it and
 * does not check the key types (a swapped key is refused by the Rust verifier).
 */
export interface SigningKey {
  readonly ed25519: KeyObject;
  readonly mlDsa65: KeyObject;
}

/** The `Signer` port for Ed25519 on native Node 26 `node:crypto` (`sign(null, message, privateKey)`). */
export function ed25519Signer(privateKey: KeyObject): Signer {
  return { id: "ed25519", sign: (message) => new Uint8Array(sign(null, message, privateKey)) };
}

/**
 * The `Signer` port for ML-DSA-65 on native Node 26 `node:crypto` (`sign(null, message, privateKey)`):
 * the pure variant with the empty context, as the Rust verifier.
 */
export function mlDsa65Signer(privateKey: KeyObject): Signer {
  return { id: "ml-dsa-65", sign: (message) => new Uint8Array(sign(null, message, privateKey)) };
}

/**
 * The raw public key of `privateKey`, derived with
 * `createPublicKey(privateKey).export({ format: "raw-public" })`: Ed25519 32 bytes, ML-DSA-65 1952
 * bytes, never SubjectPublicKeyInfo DER.
 */
export function rawPublicKey(privateKey: KeyObject): Uint8Array {
  return new Uint8Array(createPublicKey(privateKey).export({ format: "raw-public" }));
}
