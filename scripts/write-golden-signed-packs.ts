#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the golden signed packs `crates/core/pack/tests/golden/signed_packs.json` once (design.md
// "Formats" Golden vector files, decisions G71 and G72): the bytes of `sample_pack.json` signed by
// `@nolishido/pack-sdk` with one Ed25519 and one ML-DSA-65 key pair generated in memory, and the same
// envelope with its first payload byte changed. Only public keys, key ids, envelopes and expected
// outcomes are written; the private keys are never printed or written and are discarded when the
// signing function returns. Refuses to overwrite an existing file. Not run by CI or tests.
import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { computeKeyId, signPack } from "../packages/core/pack-sdk/src/index.ts";

const SAMPLE_PACK = new URL("../crates/core/pack/tests/golden/sample_pack.json", import.meta.url);
const OUTPUT = new URL("../crates/core/pack/tests/golden/signed_packs.json", import.meta.url);

/** The public half of the signing key, as a golden case lists it. */
interface GoldenKey {
  readonly keyid: string;
  readonly ed25519_hex: string;
  readonly ml_dsa_65_hex: string;
}

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * The envelope `signPack` emits for `payload` under one fresh in-memory key, parsed into an object,
 * and that key's public half. The private keys never leave this function.
 */
function signWithFreshKey(payload: Uint8Array): {
  key: GoldenKey;
  envelope: Record<string, unknown>;
} {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const ed25519Public = rawPublicKey(ed25519.publicKey);
  const mlDsa65Public = rawPublicKey(mlDsa65.publicKey);
  const signed = signPack(payload, [{ ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey }]);
  const envelope: unknown = JSON.parse(new TextDecoder().decode(signed));
  if (!isPlainObject(envelope)) {
    throw new TypeError("signPack did not emit a JSON object");
  }
  const key = {
    keyid: computeKeyId(ed25519Public, mlDsa65Public),
    ed25519_hex: ed25519Public.toHex(),
    ml_dsa_65_hex: mlDsa65Public.toHex(),
  };
  return { key, envelope };
}

/** `payload` with its first byte XOR 0x01, as standard padded base64 (decision G82 item 4). */
function firstByteAltered(payload: Uint8Array): string {
  const altered = payload.slice();
  altered[0] = (altered[0] ?? 0) ^ 0x01;
  return altered.toBase64();
}

if (existsSync(OUTPUT)) {
  console.error(
    `write-golden-signed-packs: ${fileURLToPath(OUTPUT)} already exists; refusing to overwrite it`,
  );
  process.exit(1);
}

const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
const { key, envelope } = signWithFreshKey(payload);
const golden = {
  cases: [
    {
      id: "sdk-signed-sample-pack",
      keys: [key],
      threshold: 1,
      envelope,
      expected: "accepted",
    },
    {
      id: "sdk-signed-sample-pack-payload-byte-altered",
      keys: [key],
      threshold: 1,
      envelope: { ...envelope, payload: firstByteAltered(payload) },
      expected: "refused",
    },
  ],
};
writeFileSync(OUTPUT, `${JSON.stringify(golden, null, 2)}\n`, { flag: "wx" });
console.log(`write-golden-signed-packs: wrote ${fileURLToPath(OUTPUT)}`);
