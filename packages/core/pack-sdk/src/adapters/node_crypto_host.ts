// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import {
  createHash,
  createPublicKey,
  verify,
  type AsymmetricKeyType,
  type KeyObject,
} from "node:crypto";

import type { Host } from "../ports/host.ts";

/** The `KeyObject` of the raw `publicKey`, `null` when `createPublicKey` refuses it (a wrong length). */
function rawPublicKeyObject(
  asymmetricKeyType: AsymmetricKeyType,
  publicKey: Uint8Array,
): KeyObject | null {
  try {
    return createPublicKey({ key: publicKey, format: "raw-public", asymmetricKeyType });
  } catch {
    return null;
  }
}

/**
 * Whether `signature` is valid for `message` under the raw `publicKey` of `asymmetricKeyType`
 * (`verify(null, message, key, signature)`); a raw public key `createPublicKey` refuses answers `false`.
 */
function rawKeySignatureIsValid(
  asymmetricKeyType: AsymmetricKeyType,
  publicKey: Uint8Array,
  message: Uint8Array,
  signature: Uint8Array,
): boolean {
  const key = rawPublicKeyObject(asymmetricKeyType, publicKey);
  return key !== null && verify(null, message, key, signature);
}

/** The default `Host` on native Node 26 `node:crypto` (design.md "Pack SDK and golden vectors"). */
export const nodeCryptoHost: Host = {
  verifyEd25519(publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array): boolean {
    return rawKeySignatureIsValid("ed25519", publicKey, message, signature);
  },
  verifyMlDsa65(publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array): boolean {
    return rawKeySignatureIsValid("ml-dsa-65", publicKey, message, signature);
  },
  sha256(data: Uint8Array): Uint8Array {
    return new Uint8Array(createHash("sha256").update(data).digest());
  },
};
