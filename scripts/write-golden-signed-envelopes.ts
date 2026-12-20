#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the golden signed envelopes `crates/core/trust/tests/golden/signed_envelopes.json` once
// (phase-0d-updates decisions R32, R39, R40, R40a and R42): a root metadata envelope signed by
// `@nolishido/pack-sdk`'s `signEnvelope` under the root payload type, delegating the six primary roles
// to three key pairs generated in memory (a root key for `root`, an operations key for `publishers`,
// `registry`, `release` and `licence`, a timestamp key for `timestamp`, as design.md "Keys"); a
// release-manifest-type envelope and a timestamp-type envelope signed by `signEnvelope`; and a
// timestamp-type envelope assembled by `assembleEnvelope` from `@nolishido/pack-sdk/envelope` over
// the awaited `globalThis.crypto.subtle.sign` signatures of the pre-authentication encoding. Only
// public keys, key ids, envelopes and expected outcomes are written; the private keys are never
// printed or written and are discarded when the signing function returns. Refuses to overwrite an
// existing file unless it holds exactly the neutral stub (empty root keys, empty envelope, no cases).
// Not run by CI or tests.
import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

import {
  assembleEnvelope,
  preAuthenticationEncoding,
  type EnvelopeSignature,
} from "../packages/core/pack-sdk/src/envelope.ts";
import {
  computeKeyId,
  signEnvelope,
  type SigningKey,
} from "../packages/core/pack-sdk/src/index.ts";

const OUTPUT = new URL("../crates/core/trust/tests/golden/signed_envelopes.json", import.meta.url);

/** The payload types the trust crate reserves for the `root`, `release` and `timestamp` roles. */
const ROOT_PAYLOAD_TYPE = "application/vnd.nolishido.root+json";
const RELEASE_MANIFEST_PAYLOAD_TYPE = "application/vnd.nolishido.release-manifest+json";
const TIMESTAMP_PAYLOAD_TYPE = "application/vnd.nolishido.timestamp+json";

/** The test payload bytes of the cases: opaque to `verify_for`. */
const RELEASE_MANIFEST_PAYLOAD = new TextEncoder().encode("test release manifest payload");
const TIMESTAMP_PAYLOAD = new TextEncoder().encode("test timestamp payload");

/** The root metadata version and expiry of the trust crate's `tests/root_metadata/root_payload.rs`. */
const ROOT_VERSION = 1;
const ROOT_EXPIRES_AT = 1_893_456_000;

/** The neutral stub the script may replace: empty root keys, empty envelope, no cases. */
const NEUTRAL_GOLDEN = { root: { keys: [], envelope: "" }, cases: [] };

/** The public half of a key, as the golden file lists it. */
interface GoldenKey {
  readonly keyid: string;
  readonly ed25519_hex: string;
  readonly ml_dsa_65_hex: string;
}

/** The public half of a key, as the root metadata lists it (standard padded base64). */
interface ListedKey {
  readonly keyid: string;
  readonly ed25519: string;
  readonly ml_dsa_65: string;
}

/** A key pair generated in memory: its private keys and its public half in both listings. */
interface FreshKey {
  readonly signing: SigningKey;
  readonly golden: GoldenKey;
  readonly listed: ListedKey;
}

/** One case of the golden file. */
interface GoldenCase {
  readonly id: string;
  readonly role: string;
  readonly envelope: Record<string, unknown>;
  readonly expected: "accepted";
}

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** One Ed25519 and one ML-DSA-65 key pair generated in memory, with its key id. */
function freshKey(): FreshKey {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const ed25519Public = rawPublicKey(ed25519.publicKey);
  const mlDsa65Public = rawPublicKey(mlDsa65.publicKey);
  const keyid = computeKeyId(ed25519Public, mlDsa65Public);
  return {
    signing: { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
    golden: { keyid, ed25519_hex: ed25519Public.toHex(), ml_dsa_65_hex: mlDsa65Public.toHex() },
    listed: { keyid, ed25519: ed25519Public.toBase64(), ml_dsa_65: mlDsa65Public.toBase64() },
  };
}

/** One role of the root metadata: the single `key`, threshold 1. */
function singleKeyRole(key: FreshKey): { keys: readonly ListedKey[]; threshold: number } {
  return { keys: [key.listed], threshold: 1 };
}

/** The root metadata payload delegating the six primary roles, as compact UTF-8 JSON. */
function rootMetadata(root: FreshKey, operations: FreshKey, timestamp: FreshKey): Uint8Array {
  const metadata = {
    version: ROOT_VERSION,
    expires_at: ROOT_EXPIRES_AT,
    roles: {
      root: singleKeyRole(root),
      publishers: singleKeyRole(operations),
      registry: singleKeyRole(operations),
      release: singleKeyRole(operations),
      licence: singleKeyRole(operations),
      timestamp: singleKeyRole(timestamp),
    },
  };
  return new TextEncoder().encode(JSON.stringify(metadata));
}

/** The envelope bytes parsed into a JSON object (R40a). */
function envelopeObject(envelope: Uint8Array): Record<string, unknown> {
  const parsed: unknown = JSON.parse(new TextDecoder().decode(envelope));
  if (!isPlainObject(parsed)) {
    throw new TypeError("the signer did not emit a JSON object");
  }
  return parsed;
}

/** A case accepted for `role`. */
function acceptedCase(id: string, role: string, envelope: Uint8Array): GoldenCase {
  return { id, role, envelope: envelopeObject(envelope), expected: "accepted" };
}

/**
 * The Ed25519 then ML-DSA-65 signatures of `message` by `key` through `globalThis.crypto.subtle`,
 * each private key imported from its PKCS #8 DER, listed under `keyid`.
 */
async function webCryptoSignatures(
  key: SigningKey,
  keyid: string,
  message: Uint8Array,
): Promise<EnvelopeSignature[]> {
  const { subtle } = globalThis.crypto;
  const pkcs8 = { format: "der", type: "pkcs8" } as const;
  const ed25519 = await subtle.importKey("pkcs8", key.ed25519.export(pkcs8), "Ed25519", false, [
    "sign",
  ]);
  const mlDsa65 = await subtle.importKey("pkcs8", key.mlDsa65.export(pkcs8), "ML-DSA-65", false, [
    "sign",
  ]);
  // A copy backed by an `ArrayBuffer`, the `BufferSource` WebCrypto takes.
  const data = new Uint8Array(message);
  const ed25519Sig = new Uint8Array(await subtle.sign("Ed25519", ed25519, data));
  const mlDsa65Sig = new Uint8Array(await subtle.sign("ML-DSA-65", mlDsa65, data));
  return [
    { alg: "ed25519", keyid, sig: ed25519Sig },
    { alg: "ml-dsa-65", keyid, sig: mlDsa65Sig },
  ];
}

/** The envelope of `payload` under `payloadType` assembled over the WebCrypto signatures of `key`. */
async function webCryptoAssembled(
  payloadType: string,
  payload: Uint8Array,
  key: FreshKey,
): Promise<Uint8Array> {
  const encoding = preAuthenticationEncoding(payloadType, payload);
  const signatures = await webCryptoSignatures(key.signing, key.golden.keyid, encoding);
  return assembleEnvelope(payloadType, payload, signatures);
}

/** The golden signed envelopes; the private keys never leave this function. */
async function signedEnvelopesGolden(): Promise<unknown> {
  const root = freshKey();
  const operations = freshKey();
  const timestamp = freshKey();
  const metadata = rootMetadata(root, operations, timestamp);
  const rootEnvelope = signEnvelope(ROOT_PAYLOAD_TYPE, metadata, [root.signing]);
  return {
    root: {
      keys: [root.golden, operations.golden, timestamp.golden],
      envelope: envelopeObject(rootEnvelope),
    },
    cases: [
      acceptedCase(
        "sdk-signed-release-manifest",
        "release",
        signEnvelope(RELEASE_MANIFEST_PAYLOAD_TYPE, RELEASE_MANIFEST_PAYLOAD, [operations.signing]),
      ),
      acceptedCase(
        "sdk-signed-timestamp",
        "timestamp",
        signEnvelope(TIMESTAMP_PAYLOAD_TYPE, TIMESTAMP_PAYLOAD, [timestamp.signing]),
      ),
      acceptedCase(
        "webcrypto-assembled-timestamp",
        "timestamp",
        await webCryptoAssembled(TIMESTAMP_PAYLOAD_TYPE, TIMESTAMP_PAYLOAD, timestamp),
      ),
    ],
  };
}

/** Exits unless the output is absent or holds exactly the neutral stub. */
function refuseToOverwrite(): void {
  if (!existsSync(OUTPUT)) {
    return;
  }
  const existing: unknown = JSON.parse(readFileSync(OUTPUT, "utf8"));
  if (!isDeepStrictEqual(existing, NEUTRAL_GOLDEN)) {
    console.error(
      `write-golden-signed-envelopes: ${fileURLToPath(OUTPUT)} already exists; refusing to overwrite it`,
    );
    process.exit(1);
  }
}

refuseToOverwrite();
const golden = await signedEnvelopesGolden();
writeFileSync(OUTPUT, `${JSON.stringify(golden, null, 2)}\n`);
console.log(`write-golden-signed-envelopes: wrote ${fileURLToPath(OUTPUT)}`);
