// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { Signer } from "../ports/signer.ts";
import { preAuthenticationEncoding } from "./pae.ts";

/** One key of the envelope: its key id and its signers, in the order their signatures are listed. */
export interface EnvelopeKey {
  /** The key id every signature of this key is listed under (`computeKeyId`). */
  readonly keyid: string;
  /** One signer per algorithm of the key (Ed25519 then ML-DSA-65; the order is not frozen). */
  readonly signers: readonly Signer[];
}

/**
 * The signed envelope of `payload` under `payloadType`, as the Rust trust crate's `parse_envelope`
 * reads it (`crates/core/trust/src/adapters/envelope_json.rs`): compact UTF-8 JSON
 * `{"payloadType", "payload", "signatures": [{"alg", "keyid", "sig"}]}`, where `payload` and `sig` are
 * standard padded base64 (RFC 4648 section 4). Each signer of each key signs the DSSE v1
 * pre-authentication encoding of (`payloadType`, `payload`) once; its signature is listed under the
 * key's `keyid` with the signer's `id` as `alg`, keys in the given order, each key's signers in theirs.
 */
export function signedEnvelope(
  payloadType: string,
  payload: Uint8Array,
  keys: readonly EnvelopeKey[],
): Uint8Array {
  const encoding = preAuthenticationEncoding(payloadType, payload);
  const signatures = keys.flatMap(({ keyid, signers }) =>
    signers.map((signer) => ({ alg: signer.id, keyid, sig: signer.sign(encoding).toBase64() })),
  );
  const envelope = { payloadType, payload: payload.toBase64(), signatures };
  return new TextEncoder().encode(JSON.stringify(envelope));
}
