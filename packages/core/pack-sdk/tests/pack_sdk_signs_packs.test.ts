// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Pack SDK signs packs" (pack-authoring): the SDK signs a pack into the frozen signed
// envelope with one Ed25519 and one ML-DSA-65 signature per key, under the key id it computes.
// Requirement "Repeated signature is not assembled" (pack-authoring): a key given twice signs nothing.

import { generateKeyPairSync, verify, type KeyObject } from "node:crypto";
import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { preAuthenticationEncoding } from "../src/domain/pae.ts";
import { computeKeyId, signPack, type SigningKey } from "../src/index.ts";

const SAMPLE_PACK = new URL(
  "../../../../crates/core/pack/tests/golden/sample_pack.json",
  import.meta.url,
);

const PACK_PAYLOAD_TYPE = "application/vnd.nolishido.pack+json";

const ENVELOPE_MEMBERS = ["payloadType", "payload", "signatures"] as const;

const SIGNATURE_MEMBERS = ["alg", "keyid", "sig"] as const;

/**
 * The standard base64 alphabet with optional padding: `Uint8Array.fromBase64` with
 * `lastChunkHandling: "strict"` still skips ASCII whitespace, which the Rust verifier refuses.
 */
const STANDARD_BASE64 = /^[A-Za-z0-9+/]*={0,2}$/u;

/** A test publisher key: what the SDK signs with, its expected key id and its public keys by `alg`. */
interface TestPublisherKey {
  readonly signingKey: SigningKey;
  readonly keyId: string;
  readonly publicKeys: ReadonlyMap<string, KeyObject>;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** `value` as an object holding exactly the `names` members: a missing or unknown member is refused. */
function exactMembers(
  value: unknown,
  names: readonly string[],
  where: string,
): Record<string, unknown> {
  if (!isPlainObject(value)) {
    throw new Error(`${where}: not a JSON object`);
  }
  expect(Object.keys(value).sort(), `${where}: members`).toEqual([...names].sort());
  return value;
}

function stringMember(value: unknown, where: string): string {
  if (typeof value !== "string") {
    throw new TypeError(`${where}: not a string`);
  }
  return value;
}

/** The bytes of `value`, refused unless it is standard padded base64. */
function bytesFromStandardBase64(value: unknown, where: string): Uint8Array {
  const text = stringMember(value, where);
  expect(text, `${where}: standard base64 alphabet`).toMatch(STANDARD_BASE64);
  return Uint8Array.fromBase64(text, { lastChunkHandling: "strict" });
}

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

/** A fresh in-memory publisher key pair, with the key id computed from its raw public keys. */
function testPublisherKey(): TestPublisherKey {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  return {
    signingKey: { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
    keyId: computeKeyId(rawPublicKey(ed25519.publicKey), rawPublicKey(mlDsa65.publicKey)),
    publicKeys: new Map([
      ["ed25519", ed25519.publicKey],
      ["ml-dsa-65", mlDsa65.publicKey],
    ]),
  };
}

/**
 * The signature entries of the signed envelope `signed`, once the envelope is checked: compact UTF-8
 * JSON with exactly its members, the pack payload type and `payload` as the base64 of `payload`.
 */
function envelopeSignatures(signed: Uint8Array, payload: Uint8Array): Record<string, unknown>[] {
  expect(signed.length, "signed envelope bytes").toBeGreaterThan(0);
  const parsed: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(signed));
  const envelope = exactMembers(parsed, ENVELOPE_MEMBERS, "envelope");
  expect(envelope.payloadType).toBe(PACK_PAYLOAD_TYPE);
  expect(bytesFromStandardBase64(envelope.payload, "envelope: payload")).toEqual(payload);
  if (!Array.isArray(envelope.signatures)) {
    throw new TypeError("envelope: signatures is not an array");
  }
  return envelope.signatures.map((entry: unknown) =>
    exactMembers(entry, SIGNATURE_MEMBERS, "signature"),
  );
}

/** The sorted `alg` members of `signatures`. */
function algorithms(signatures: readonly Record<string, unknown>[]): string[] {
  return signatures.map(({ alg }) => stringMember(alg, "signature: alg")).sort();
}

/** Asserts that `signature` verifies with `node:crypto` over `encoding` under its `alg`'s public key. */
function expectSignatureVerifies(
  signature: Record<string, unknown>,
  publicKeys: ReadonlyMap<string, KeyObject>,
  encoding: Uint8Array,
): void {
  const alg = stringMember(signature.alg, "signature: alg");
  const publicKey = publicKeys.get(alg);
  if (publicKey === undefined) {
    throw new Error(`no public key for ${alg}`);
  }
  const sig = bytesFromStandardBase64(signature.sig, `${alg}: sig`);
  expect(verify(null, encoding, publicKey, sig), `${alg} signature verifies`).toBe(true);
}

describe("Pack SDK signs packs", () => {
  it("SDK envelope signs both algorithms per key", () => {
    const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
    const key = testPublisherKey();

    const signed = signPack(payload, [key.signingKey]);

    const signatures = envelopeSignatures(signed, payload);
    expect(algorithms(signatures)).toEqual(["ed25519", "ml-dsa-65"]);
    const encoding = preAuthenticationEncoding(PACK_PAYLOAD_TYPE, payload);
    for (const signature of signatures) {
      expect(signature.keyid, `${String(signature.alg)} keyid`).toBe(key.keyId);
      expectSignatureVerifies(signature, key.publicKeys, encoding);
    }
  });

  it("SDK envelope signs every key", () => {
    const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
    const keys = [testPublisherKey(), testPublisherKey()] as const;

    const signed = signPack(payload, [keys[0].signingKey, keys[1].signingKey]);

    const signatures = envelopeSignatures(signed, payload);
    expect(signatures, "signature entries").toHaveLength(4);
    const encoding = preAuthenticationEncoding(PACK_PAYLOAD_TYPE, payload);
    for (const key of keys) {
      const own = signatures.filter(({ keyid }) => keyid === key.keyId);
      expect(algorithms(own), `algorithms under ${key.keyId}`).toEqual(["ed25519", "ml-dsa-65"]);
      for (const signature of own) {
        expectSignatureVerifies(signature, key.publicKeys, encoding);
      }
    }
  });
});

describe("Repeated signature is not assembled", () => {
  it("Key given twice signs nothing", () => {
    const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
    const { signingKey } = testPublisherKey();

    expect(() => signPack(payload, [signingKey, signingKey])).toThrow(TypeError);
  });
});
