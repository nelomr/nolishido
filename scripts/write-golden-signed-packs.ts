#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the golden signed packs `crates/core/pack/tests/golden/signed_packs.json` once (design.md
// "Formats" Golden vector files, decisions G71 and G72): the bytes of `sample_pack.json` signed by
// `@nolishido/pack-sdk` with one Ed25519 and one ML-DSA-65 key pair generated in memory, and the same
// envelope with its first payload byte changed. With `--refusals` it writes only the golden refusal
// vectors `crates/core/pack/tests/golden/refusals.json` instead (decisions G97, G98 and G107): nine
// packs, each signed with its own key pairs generated in memory, each refused with the code its case
// records. Only public keys, key ids, envelopes and expected outcomes are written; the private keys
// are never printed or written and are discarded when the signing function returns. Refuses to
// overwrite an existing file. Not run by CI or tests.
import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import {
  ed25519Signer,
  mlDsa65Signer,
  type SigningKey,
} from "../packages/core/pack-sdk/src/adapters/node_crypto_signers.ts";
import { signedEnvelope } from "../packages/core/pack-sdk/src/domain/signed_envelope.ts";
import { computeKeyId, signPack } from "../packages/core/pack-sdk/src/index.ts";

const SAMPLE_PACK = new URL("../crates/core/pack/tests/golden/sample_pack.json", import.meta.url);
const OUTPUT = new URL("../crates/core/pack/tests/golden/signed_packs.json", import.meta.url);
const REFUSALS_OUTPUT = new URL("../crates/core/pack/tests/golden/refusals.json", import.meta.url);

/** A payload type other than the pack's: the trust crate's registry index payload type. */
const REGISTRY_INDEX_PAYLOAD_TYPE = "application/vnd.nolishido.registry-index+json";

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

/** One case of the golden refusal vectors (design.md "Formats" Golden refusal vectors). */
interface RefusalCase {
  readonly id: string;
  readonly keys: readonly { readonly ed25519_hex: string; readonly ml_dsa_65_hex: string }[];
  readonly threshold: number;
  readonly envelope: Record<string, unknown>;
  readonly expected_error: string;
}

/** Signs `payload` under one key, listed under `keyid`, into envelope bytes. */
type SignWith = (payload: Uint8Array, key: SigningKey, keyid: string) => Uint8Array;

/** The raw public key bytes (Ed25519 32 bytes, ML-DSA-65 1952 bytes), never SubjectPublicKeyInfo DER. */
function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The envelope `signPack` emits for `payload` under `key`. */
function signedAsPack(payload: Uint8Array, key: SigningKey): Uint8Array {
  return signPack(payload, [key]);
}

/** The envelope of `payload` signed as `signPack` signs it, under the registry index payload type. */
function signedAsRegistryIndex(payload: Uint8Array, key: SigningKey, keyid: string): Uint8Array {
  const signers = [ed25519Signer(key.ed25519), mlDsa65Signer(key.mlDsa65)];
  return signedEnvelope(REGISTRY_INDEX_PAYLOAD_TYPE, payload, [{ keyid, signers }]);
}

/**
 * The envelope `signWith` emits for `payload` under one fresh in-memory key (by default `signPack`),
 * parsed into an object, and that key's public half. The private keys never leave this function.
 */
function signWithFreshKey(payload: Uint8Array, signWith: SignWith = signedAsPack): SignedCase {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const ed25519Public = rawPublicKey(ed25519.publicKey);
  const mlDsa65Public = rawPublicKey(mlDsa65.publicKey);
  const keyid = computeKeyId(ed25519Public, mlDsa65Public);
  const signingKey = { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey };
  const envelope: unknown = JSON.parse(
    new TextDecoder().decode(signWith(payload, signingKey, keyid)),
  );
  if (!isPlainObject(envelope)) {
    throw new TypeError("the signer did not emit a JSON object");
  }
  const key = {
    keyid,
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
function refusalCase(
  id: string,
  signed: SignedCase,
  expectedError: string,
  threshold = 1,
): RefusalCase {
  const { ed25519_hex, ml_dsa_65_hex } = signed.key;
  return {
    id,
    keys: [{ ed25519_hex, ml_dsa_65_hex }],
    threshold,
    envelope: signed.envelope,
    expected_error: expectedError,
  };
}

/** `signed` with some envelope members replaced or added after signing. */
function withEnvelopeMembers(signed: SignedCase, members: Record<string, unknown>): SignedCase {
  return { key: signed.key, envelope: { ...signed.envelope, ...members } };
}

/** The refusals of the envelope itself, over the sample pack bytes. */
function envelopeRefusals(payload: Uint8Array): RefusalCase[] {
  const unknownMember = { comment: "not defined by the format" };
  return [
    refusalCase(
      "envelope-unknown-member",
      withEnvelopeMembers(signWithFreshKey(payload), unknownMember),
      "Trust.Malformed.Shape",
    ),
    refusalCase(
      "envelope-payload-not-base64",
      withEnvelopeMembers(signWithFreshKey(payload), { payload: "%%not base64%%" }),
      "Trust.Malformed.Base64",
    ),
    refusalCase(
      "payload-byte-altered",
      withEnvelopeMembers(signWithFreshKey(payload), { payload: firstByteAltered(payload) }),
      "Trust.ThresholdNotMet",
    ),
    refusalCase(
      "wrong-payload-type",
      signWithFreshKey(payload, signedAsRegistryIndex),
      "Trust.WrongPayloadType",
    ),
  ];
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
  ];
}

/** The golden refusal vectors: the nine cases of design.md "Formats" Golden refusal vectors. */
function refusalsGolden(payload: Uint8Array): { cases: readonly RefusalCase[] } {
  const manifest: unknown = JSON.parse(new TextDecoder().decode(payload));
  if (!isPlainObject(manifest)) {
    throw new TypeError("sample_pack.json is not a JSON object");
  }
  const thresholdZero = refusalCase(
    "threshold-zero",
    signWithFreshKey(payload),
    "Trust.Malformed.Shape",
    0,
  );
  return { cases: [...envelopeRefusals(payload), ...manifestRefusals(manifest), thresholdZero] };
}

/** Writes the golden `build` returns to `output`, refusing to overwrite an existing file. */
function writeGolden(output: URL, build: () => unknown): void {
  if (existsSync(output)) {
    console.error(
      `write-golden-signed-packs: ${fileURLToPath(output)} already exists; refusing to overwrite it`,
    );
    process.exit(1);
  }
  writeFileSync(output, `${JSON.stringify(build(), null, 2)}\n`, { flag: "wx" });
  console.log(`write-golden-signed-packs: wrote ${fileURLToPath(output)}`);
}

const { values } = parseArgs({ options: { refusals: { type: "boolean", default: false } } });
const payload = new Uint8Array(readFileSync(SAMPLE_PACK));
if (values.refusals) {
  writeGolden(REFUSALS_OUTPUT, () => refusalsGolden(payload));
} else {
  writeGolden(OUTPUT, () => signedPacksGolden(payload));
}
