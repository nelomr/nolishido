#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the golden signed packs `crates/core/pack/tests/golden/signed_packs.json`: the bytes of
// `sample_pack.json` signed by `@nolishido/pack-sdk` with one Ed25519 and one ML-DSA-65 key pair
// generated in memory, and the same envelope with its first payload byte changed. With `--refusals` it
// writes only the golden refusal vectors `crates/core/pack/tests/golden/refusals.json` instead: ten
// cases, each refused with the code it records. The five that are refused before the manifest is read
// pass through from the committed file as they are; the other five are variants of the sample manifest,
// each signed with its own key pairs generated in memory. `--out <path>` writes to that path instead of
// the committed file. Only public keys, key ids, envelopes and expected outcomes are written; the private
// keys are never printed or written and are discarded when the signing function returns. Refuses to sign
// when the catalog of `sample_pack.json` is not that of `sample_catalog.json`, and to overwrite an
// existing file. Not run by CI or tests.
import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual, parseArgs } from "node:util";

import { computeKeyId, signPack } from "../packages/core/pack-sdk/src/index.ts";

const SAMPLE_PACK = new URL("../crates/core/pack/tests/golden/sample_pack.json", import.meta.url);
const SAMPLE_CATALOG = new URL(
  "../crates/core/pack/tests/golden/sample_catalog.json",
  import.meta.url,
);
const SIGNED_PACKS = new URL("../crates/core/pack/tests/golden/signed_packs.json", import.meta.url);
const REFUSALS = new URL("../crates/core/pack/tests/golden/refusals.json", import.meta.url);

/** The refusals of the envelope itself, passed through ahead of the refusals of the manifest. */
const ENVELOPE_REFUSAL_IDS = [
  "envelope-unknown-member",
  "envelope-payload-not-base64",
  "payload-byte-altered",
  "wrong-payload-type",
] as const;

/** The refusal of a threshold of zero, passed through after the refusals of the manifest. */
const THRESHOLD_REFUSAL_ID = "threshold-zero";

/** The public half of the signing key, as a golden case lists it. */
interface GoldenKey {
  readonly keyid: string;
  readonly ed25519_hex: string;
  readonly ml_dsa_65_hex: string;
}

/** An envelope parsed into an object and the public half of the key that signed it. */
interface SignedCase {
  readonly key: GoldenKey;
  readonly envelope: Record<string, unknown>;
}

/** One case of the golden refusal vectors. */
interface RefusalCase {
  readonly id: string;
  readonly keys: readonly { readonly ed25519_hex: string; readonly ml_dsa_65_hex: string }[];
  readonly threshold: number;
  readonly envelope: Record<string, unknown>;
  readonly expected_error: string;
}

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The JSON object that `bytes`, the contents of `file`, hold. */
function parsedObject(bytes: Uint8Array, file: string): Record<string, unknown> {
  const parsed: unknown = JSON.parse(new TextDecoder().decode(bytes));
  if (!isPlainObject(parsed)) {
    throw new TypeError(`${file} is not a JSON object`);
  }
  return parsed;
}

/**
 * The envelope `signPack` emits for `payload` under one fresh in-memory key, parsed into an object, and
 * that key's public half. The private keys never leave this function.
 */
function signWithFreshKey(payload: Uint8Array): SignedCase {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const ed25519Public = rawPublicKey(ed25519.publicKey);
  const mlDsa65Public = rawPublicKey(mlDsa65.publicKey);
  const keyid = computeKeyId(ed25519Public, mlDsa65Public);
  const signingKey = { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey };
  const envelope = parsedObject(signPack(payload, [signingKey]), "the envelope of the signer");
  const key = {
    keyid,
    ed25519_hex: ed25519Public.toHex(),
    ml_dsa_65_hex: mlDsa65Public.toHex(),
  };
  return { key, envelope };
}

/** `payload` with its first byte XOR 0x01, as standard padded base64. */
function firstByteAltered(payload: Uint8Array): string {
  const altered = payload.slice();
  altered[0] = (altered[0] ?? 0) ^ 0x01;
  return altered.toBase64();
}

/** The golden signed packs: the sample pack signed by the SDK, accepted, and its altered copy. */
function signedPacksGolden(payload: Uint8Array): { cases: readonly unknown[] } {
  const { key, envelope } = signWithFreshKey(payload);
  return {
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
}

/** A refusal case: the raw public key pair of `signed` (no key id), its envelope and its code. */
function refusalCase(id: string, signed: SignedCase, expectedError: string): RefusalCase {
  const { ed25519_hex, ml_dsa_65_hex } = signed.key;
  return {
    id,
    keys: [{ ed25519_hex, ml_dsa_65_hex }],
    threshold: 1,
    envelope: signed.envelope,
    expected_error: expectedError,
  };
}

/** `manifest` serialized as compact JSON and signed by the SDK under a fresh key. */
function signedManifest(manifest: Record<string, unknown>): SignedCase {
  return signWithFreshKey(new TextEncoder().encode(JSON.stringify(manifest)));
}

/** The refusals of the manifest, each a variant of the sample manifest signed as a pack. */
function manifestRefusals(manifest: Record<string, unknown>): RefusalCase[] {
  const assets = { logo: { media_type: "text/plain", data: "U2FtcGxlIGFzc2V0Lg" } };
  const withoutDisclaimer = Object.fromEntries(
    Object.entries(manifest).filter(([name]) => name !== "disclaimer"),
  );
  return [
    refusalCase(
      "manifest-unknown-member",
      signedManifest({ ...manifest, homepage: "https://example.org" }),
      "Malformed.Shape",
    ),
    refusalCase(
      "asset-data-not-base64",
      signedManifest({ ...manifest, assets }),
      "Malformed.Base64",
    ),
    refusalCase(
      "unknown-format-version",
      signedManifest({ ...manifest, format_version: 2 }),
      "UnknownFormatVersion",
    ),
    refusalCase(
      "missing-disclaimer",
      signedManifest(withoutDisclaimer),
      "MissingSection.Disclaimer",
    ),
    refusalCase(
      "catalog-without-schema",
      signedManifest({ ...manifest, catalog: {} }),
      "Catalog.Shape",
    ),
  ];
}

/** The cases of the committed golden refusal vectors. */
function committedRefusals(): readonly unknown[] {
  const { cases } = parsedObject(readFileSync(REFUSALS), "refusals.json");
  if (!Array.isArray(cases)) {
    throw new TypeError("refusals.json: cases is not an array");
  }
  return cases;
}

/** The case of `committed` named `id`, as it is. */
function committedCase(committed: readonly unknown[], id: string): unknown {
  const found = committed.find((entry) => isPlainObject(entry) && entry.id === id);
  if (found === undefined) {
    throw new Error(`refusals.json holds no case ${id}`);
  }
  return found;
}

/** The golden refusal vectors: five committed cases as they are, and five signed again. */
function refusalsGolden(manifest: Record<string, unknown>): { cases: readonly unknown[] } {
  const committed = committedRefusals();
  return {
    cases: [
      ...ENVELOPE_REFUSAL_IDS.map((id) => committedCase(committed, id)),
      ...manifestRefusals(manifest),
      committedCase(committed, THRESHOLD_REFUSAL_ID),
    ],
  };
}

/** Exits unless `manifest`, the sample pack, holds the sample catalog. */
function requireSampleCatalog(manifest: Record<string, unknown>): void {
  const catalog = parsedObject(readFileSync(SAMPLE_CATALOG), "sample_catalog.json");
  if (!isDeepStrictEqual(manifest.catalog, catalog)) {
    console.error(
      "write-golden-signed-packs: the catalog of sample_pack.json is not that of sample_catalog.json; refusing to sign it",
    );
    process.exit(1);
  }
}

/** Writes the golden `build` returns to `output`, refusing to overwrite an existing file. */
function writeGolden(output: string, build: () => unknown): void {
  if (existsSync(output)) {
    console.error(`write-golden-signed-packs: ${output} already exists; refusing to overwrite it`);
    process.exit(1);
  }
  writeFileSync(output, `${JSON.stringify(build(), null, 2)}\n`, { flag: "wx" });
  console.log(`write-golden-signed-packs: wrote ${output}`);
}

const { values } = parseArgs({
  options: { refusals: { type: "boolean", default: false }, out: { type: "string" } },
});
const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
const manifest = parsedObject(payload, "sample_pack.json");
requireSampleCatalog(manifest);
if (values.refusals) {
  writeGolden(values.out ?? fileURLToPath(REFUSALS), () => refusalsGolden(manifest));
} else {
  writeGolden(values.out ?? fileURLToPath(SIGNED_PACKS), () => signedPacksGolden(payload));
}
