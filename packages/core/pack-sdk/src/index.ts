// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { nodeCryptoDigest } from "./adapters/node_crypto_digest.ts";
import { nodeCryptoHost } from "./adapters/node_crypto_host.ts";
import {
  ed25519Signer,
  mlDsa65Signer,
  rawPublicKey,
  type SigningKey,
} from "./adapters/node_crypto_signers.ts";
import {
  previewAnswerInWasm,
  previewRequestInWasm,
  validatePackInWasm,
} from "./adapters/pack_verifier_wasm.ts";
import { keyId } from "./domain/key_id.ts";
import { PackValidationError } from "./domain/pack_validation_error.ts";
import {
  answerArguments,
  catalogArgument,
  requestArguments,
  type AnswerRequest,
} from "./domain/preview_arguments.ts";
import type { PublisherKeyPair } from "./domain/publisher_key_pair.ts";
import { isSignatureThreshold } from "./domain/signature_threshold.ts";
import { signedEnvelope } from "./domain/signed_envelope.ts";
import type { AnswerPreview } from "./domain/wasm_preview_answer.ts";
import type { Host } from "./ports/host.ts";

export type { SigningKey } from "./adapters/node_crypto_signers.ts";
export { PackValidationError } from "./domain/pack_validation_error.ts";
export type { AnswerRequest } from "./domain/preview_arguments.ts";
export { PreviewError } from "./domain/preview_error.ts";
export type { PublisherKeyPair } from "./domain/publisher_key_pair.ts";
export type { AnswerLine, AnswerPreview } from "./domain/wasm_preview_answer.ts";
export type { Host } from "./ports/host.ts";

/** The payload type of a signed pack envelope (the Rust pack crate's `pack_payload_type.rs`). */
const PACK_PAYLOAD_TYPE = "application/vnd.nolishido.pack+json";

/**
 * The signed pack envelope of `payload` (the caller's manifest bytes, signed as given and not
 * validated): `signEnvelope` under the payload type `application/vnd.nolishido.pack+json`. Throws a
 * `TypeError` when a signature is repeated, as when a key is given twice.
 */
export function signPack(
  payload: Uint8Array,
  keys: readonly [SigningKey, ...SigningKey[]],
): Uint8Array {
  return signEnvelope(PACK_PAYLOAD_TYPE, payload, keys);
}

/**
 * The signed envelope of `payload` under `payloadType` (both signed as given, not validated): compact
 * UTF-8 JSON with `payloadType`, `payload` and `signatures[{alg, keyid, sig}]` (standard padded
 * base64), exactly as the Rust verifier reads it. Per key, one Ed25519 then one ML-DSA-65 signature
 * over the DSSE v1 pre-authentication encoding, under the key id computed from the key's raw public
 * keys (`computeKeyId`), assembled by `assembleEnvelope`. Throws a `TypeError` when a signature is
 * repeated, as when a key is given twice.
 */
export function signEnvelope(
  payloadType: string,
  payload: Uint8Array,
  keys: readonly [SigningKey, ...SigningKey[]],
): Uint8Array {
  const envelopeKeys = keys.map((key) => ({
    keyid: computeKeyId(rawPublicKey(key.ed25519), rawPublicKey(key.mlDsa65)),
    signers: [ed25519Signer(key.ed25519), mlDsa65Signer(key.mlDsa65)],
  }));
  return signedEnvelope(payloadType, payload, envelopeKeys);
}

/**
 * The key id of a publisher key, from its raw Ed25519 and ML-DSA-65 public keys: the 64-character
 * lowercase hex string the Rust verifier expects under `keyid`.
 */
export function computeKeyId(ed25519PublicKey: Uint8Array, mlDsa65PublicKey: Uint8Array): string {
  return keyId(ed25519PublicKey, mlDsa65PublicKey, nodeCryptoDigest);
}

/**
 * Validates a signed pack envelope with the Rust verifier compiled to wasm, against the publisher's raw
 * public key pairs: returns on acceptance, throws `PackValidationError` on refusal. `threshold` defaults
 * to 1 and `host` to the `node:crypto` host.
 */
export function validatePack(
  envelope: Uint8Array,
  publisherKeys: readonly PublisherKeyPair[],
  options?: { threshold?: number; host?: Host },
): void {
  const threshold = options?.threshold ?? 1;
  if (!isSignatureThreshold(threshold)) {
    throw new PackValidationError("Trust.Malformed.Shape");
  }
  validatePackInWasm(envelope, publisherKeys, threshold, options?.host ?? nodeCryptoHost);
}

/**
 * The answer of a question type of `catalog` over a recorded response, rendered by the app's own code
 * compiled to wasm: its lines, language, whether it is a refusal and the fields it reads. A refusal is a
 * `PreviewError`.
 */
export function previewAnswer(catalog: Uint8Array, preview: AnswerRequest): AnswerPreview {
  return previewAnswerInWasm(catalogArgument(catalog), answerArguments(preview));
}

/**
 * The path and query the app builds for a question type of `catalog` with these inputs. A refusal is a
 * `PreviewError`.
 */
export function previewRequest(
  catalog: Uint8Array,
  request: Pick<AnswerRequest, "type" | "inputs">,
): string {
  return previewRequestInWasm(catalogArgument(catalog), requestArguments(request));
}
