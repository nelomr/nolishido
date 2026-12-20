// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Throwaway Ed25519 + ML-DSA-65 key pairs generated in memory for the updater end-to-end release,
// as the golden envelope script makes them, and the envelopes they sign through the host-agnostic
// `@nolishido/pack-sdk/envelope` entry: `node:crypto` signs the pre-authentication encoding, as the
// production timestamp signer does with WebCrypto. The private keys are never printed or written.
import { generateKeyPairSync, sign, type KeyObject } from "node:crypto";

import { nodeCryptoDigest } from "../../packages/core/pack-sdk/src/adapters/node_crypto_digest.ts";
import { keyId } from "../../packages/core/pack-sdk/src/domain/key_id.ts";
import {
  assembleEnvelope,
  preAuthenticationEncoding,
} from "../../packages/core/pack-sdk/src/envelope.ts";
import type { ListedKey } from "./release-documents.ts";

/** A key pair generated in memory: its private keys and its public half as the root lists it. */
export interface TestKey {
  readonly ed25519: KeyObject;
  readonly mlDsa65: KeyObject;
  readonly listed: ListedKey;
}

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

/** One Ed25519 and one ML-DSA-65 key pair generated in memory, with its key id. */
export function freshKey(): TestKey {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const ed25519Public = rawPublicKey(ed25519.publicKey);
  const mlDsa65Public = rawPublicKey(mlDsa65.publicKey);
  return {
    ed25519: ed25519.privateKey,
    mlDsa65: mlDsa65.privateKey,
    listed: {
      keyid: keyId(ed25519Public, mlDsa65Public, nodeCryptoDigest),
      ed25519: ed25519Public.toBase64(),
      ml_dsa_65: mlDsa65Public.toBase64(),
    },
  };
}

/** The envelope of `payload` under `payloadType`: one Ed25519 then one ML-DSA-65 signature by `key`. */
export function signedEnvelope(payloadType: string, payload: Uint8Array, key: TestKey): Uint8Array {
  const encoding = preAuthenticationEncoding(payloadType, payload);
  const keyid = key.listed.keyid;
  return assembleEnvelope(payloadType, payload, [
    { alg: "ed25519", keyid, sig: new Uint8Array(sign(null, encoding, key.ed25519)) },
    { alg: "ml-dsa-65", keyid, sig: new Uint8Array(sign(null, encoding, key.mlDsa65)) },
  ]);
}
