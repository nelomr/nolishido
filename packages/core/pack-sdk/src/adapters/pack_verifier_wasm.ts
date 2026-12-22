// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import {
  previewAnswer as wasmPreviewAnswer,
  previewRequest as wasmPreviewRequest,
  validatePack as wasmValidatePack,
  verifySignature as wasmVerifySignature,
} from "../../wasm/nolishido_pack.js";
import type { AnswerArguments, RequestArguments } from "../domain/preview_arguments.ts";
import type { PublisherKeyPair } from "../domain/publisher_key_pair.ts";
import { packRefusal } from "../domain/wasm_answer_code.ts";
import {
  readAnswerPreview,
  readRequestText,
  type AnswerPreview,
} from "../domain/wasm_preview_answer.ts";
import type { Host } from "../ports/host.ts";

/**
 * Validates `envelope` with the wasm verifier's `validatePack` export: returns on `{ ok: true }`,
 * throws `PackValidationError` on any other answer.
 */
export function validatePackInWasm(
  envelope: Uint8Array,
  publisherKeys: readonly PublisherKeyPair[],
  threshold: number,
  host: Host,
): void {
  const refusal = packRefusal(wasmValidatePack(envelope, [...publisherKeys], threshold, host));
  if (refusal !== null) {
    throw refusal;
  }
}

/** The answer preview of the wasm `previewAnswer` export. */
export function previewAnswerInWasm(catalog: Uint8Array, checked: AnswerArguments): AnswerPreview {
  const { type, language, inputs, response } = checked;
  return readAnswerPreview(wasmPreviewAnswer(catalog, type, language, inputs, response));
}

/** The request text of the wasm `previewRequest` export. */
export function previewRequestInWasm(catalog: Uint8Array, checked: RequestArguments): string {
  return readRequestText(wasmPreviewRequest(catalog, checked.type, checked.inputs));
}

/** One signature check over the raw `message` through the wasm `verifySignature` export. */
export function verifySignature(
  alg: string,
  publicKey: Uint8Array,
  message: Uint8Array,
  signature: Uint8Array,
  host: Host,
): boolean {
  return wasmVerifySignature(alg, publicKey, message, signature, host);
}
