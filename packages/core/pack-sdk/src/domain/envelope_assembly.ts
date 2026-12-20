// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { Signer } from "../ports/signer.ts";

/** One signature of the envelope: its algorithm's wire id, its key id and its raw signature bytes. */
export interface EnvelopeSignature {
  /** The algorithm's wire id in the envelope's `alg` member. */
  readonly alg: Signer["id"];
  /** The key id the signature is listed under (`computeKeyId`). */
  readonly keyid: string;
  /** The raw signature over the DSSE v1 pre-authentication encoding (base64 encoded on assembly). */
  readonly sig: Uint8Array;
}

/**
 * The signed envelope of `payload` under `payloadType` with the given `signatures`, as the Rust trust
 * crate's `parse_envelope` reads it (`crates/core/trust/src/adapters/envelope_json.rs`): compact
 * UTF-8 JSON `{"payloadType", "payload", "signatures": [{"alg", "keyid", "sig"}]}`, where `payload`
 * and `sig` are standard padded base64 (RFC 4648 section 4), the signatures in the given order. It
 * neither signs nor checks: each signature must already cover the DSSE v1 pre-authentication encoding
 * of (`payloadType`, `payload`).
 */
export function assembleEnvelope(
  payloadType: string,
  payload: Uint8Array,
  signatures: readonly EnvelopeSignature[],
): Uint8Array {
  const envelope = {
    payloadType,
    payload: payload.toBase64(),
    signatures: signatures.map(({ alg, keyid, sig }) => ({ alg, keyid, sig: sig.toBase64() })),
  };
  return new TextEncoder().encode(JSON.stringify(envelope));
}
