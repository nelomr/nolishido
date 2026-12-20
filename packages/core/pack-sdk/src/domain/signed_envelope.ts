// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { Signer } from "../ports/signer.ts";
import { assembleEnvelope, type EnvelopeSignature } from "./envelope_assembly.ts";
import { preAuthenticationEncoding } from "./pae.ts";

/** One key of the envelope: its key id and its signers, in the order their signatures are listed. */
export interface EnvelopeKey {
  /** The key id every signature of this key is listed under (`computeKeyId`). */
  readonly keyid: string;
  /** One signer per algorithm of the key (Ed25519 then ML-DSA-65; the order is not frozen). */
  readonly signers: readonly Signer[];
}

/**
 * The signatures of the DSSE v1 pre-authentication encoding of (`payloadType`, `payload`): each
 * signer of each key signs it once; its signature is listed under the key's `keyid` with the
 * signer's `id` as `alg`, keys in the given order, each key's signers in theirs.
 */
function envelopeSignatures(
  payloadType: string,
  payload: Uint8Array,
  keys: readonly EnvelopeKey[],
): EnvelopeSignature[] {
  const encoding = preAuthenticationEncoding(payloadType, payload);
  return keys.flatMap(({ keyid, signers }) =>
    signers.map((signer) => ({ alg: signer.id, keyid, sig: signer.sign(encoding) })),
  );
}

/**
 * The signed envelope of `payload` under `payloadType`: the signatures of every signer of `keys`
 * (`envelopeSignatures`), assembled by `assembleEnvelope`, the one assembly of the format.
 */
export function signedEnvelope(
  payloadType: string,
  payload: Uint8Array,
  keys: readonly EnvelopeKey[],
): Uint8Array {
  return assembleEnvelope(payloadType, payload, envelopeSignatures(payloadType, payload, keys));
}
