// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import {
  validatePack as wasmValidatePack,
  verifySignature as wasmVerifySignature,
} from "../../wasm/nolishido_pack.js";
import { PackValidationError } from "../domain/pack_validation_error.ts";
import type { PublisherKeyPair } from "../domain/publisher_key_pair.ts";
import { wasmAnswerCode } from "../domain/wasm_answer_code.ts";
import type { Host } from "../ports/host.ts";

/**
 * Validates `envelope` with the wasm verifier's `validatePack` export: returns on `{ ok: true }`,
 * throws `PackValidationError` on any other answer (G108, G110).
 */
export function validatePackInWasm(
  envelope: Uint8Array,
  publisherKeys: readonly PublisherKeyPair[],
  threshold: number,
  host: Host,
): void {
  const code = wasmAnswerCode(wasmValidatePack(envelope, [...publisherKeys], threshold, host));
  if (code !== null) {
    throw new PackValidationError(code);
  }
}

/** One signature check over the raw `message` through the wasm `verifySignature` export (G94). */
export function verifySignature(
  alg: string,
  publicKey: Uint8Array,
  message: Uint8Array,
  signature: Uint8Array,
  host: Host,
): boolean {
  return wasmVerifySignature(alg, publicKey, message, signature, host);
}
