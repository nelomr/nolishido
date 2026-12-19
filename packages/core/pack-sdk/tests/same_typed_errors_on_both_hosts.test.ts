// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Same typed errors on both hosts" (pack-authoring, condition 4, G90, G97, G107): the
// TypeScript half of the refusals the native Rust verifier also gives. The golden refusal vectors of
// `crates/core/pack/tests/golden/refusals.json` are read with the same strictness as the Rust runner
// (`crates/core/pack/tests/golden_vectors/refusal_vectors.rs`). The oversized refusals are not vectors
// (a committed one would be over 25 MiB): their TypeScript half is `pack_sdk_validates_packs.test.ts`.

import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { nodeCryptoHost } from "../src/adapters/node_crypto_host.ts";
import { PackValidationError, validatePack, type PublisherKeyPair } from "../src/index.ts";
import { bytesFromLowercaseHex } from "./lowercase_hex.ts";

const REFUSAL_VECTORS = new URL(
  "../../../../crates/core/pack/tests/golden/refusals.json",
  import.meta.url,
);

const REFUSAL_CASE_MEMBERS = ["id", "keys", "threshold", "envelope", "expected_error"] as const;

const KEY_PAIR_MEMBERS = ["ed25519_hex", "ml_dsa_65_hex"] as const;

/** The cases design.md "Formats" Golden refusal vectors names, `threshold-zero` included (G107). */
const REFUSAL_CASE_IDS = [
  "envelope-unknown-member",
  "envelope-payload-not-base64",
  "payload-byte-altered",
  "wrong-payload-type",
  "manifest-unknown-member",
  "asset-data-not-base64",
  "unknown-format-version",
  "missing-disclaimer",
  "threshold-zero",
] as const;

type JsonObject = Record<string, unknown>;

function isPlainObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** `value` as an object holding exactly the `names` members: a missing or unknown member is refused. */
function exactMembers(value: unknown, names: readonly string[], where: string): JsonObject {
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

function arrayMember(value: unknown, where: string): unknown[] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${where}: not an array`);
  }
  return value;
}

/** A JSON integer, as the Rust runner reads `threshold` into a `u32`. */
function integerMember(value: unknown, where: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) {
    throw new TypeError(`${where}: not a non-negative JSON integer`);
  }
  return value;
}

/** The `cases` of `refusals.json`: each a JSON object, with unique ids that are exactly the named cases. */
function refusalCases(): JsonObject[] {
  const parsed: unknown = JSON.parse(readFileSync(REFUSAL_VECTORS, "utf8"));
  const { cases } = exactMembers(parsed, ["cases"], "refusals.json");
  const entries = arrayMember(cases, "refusals.json: cases").map((entry) =>
    exactMembers(entry, REFUSAL_CASE_MEMBERS, "refusals.json case"),
  );
  const ids = entries.map((entry) => stringMember(entry.id, "refusals.json: id"));
  expect(new Set(ids).size, "unique case ids").toBe(ids.length);
  expect(ids.toSorted(), "the named cases").toEqual(REFUSAL_CASE_IDS.toSorted());
  return entries;
}

/** The raw public key pair of a golden key, refused unless both keys are lowercase hex of whole bytes. */
function publisherKeyPair(value: unknown, where: string): PublisherKeyPair {
  const key = exactMembers(value, KEY_PAIR_MEMBERS, `${where}: key`);
  return {
    ed25519: bytesFromLowercaseHex(stringMember(key.ed25519_hex, `${where}: ed25519_hex`)),
    mlDsa65: bytesFromLowercaseHex(stringMember(key.ml_dsa_65_hex, `${where}: ml_dsa_65_hex`)),
  };
}

/** How `validatePack` ended: `accepted`, the `PackValidationError` code, or what else was thrown. */
function validationOutcome(
  envelope: Uint8Array,
  publisherKeys: readonly PublisherKeyPair[],
  threshold: number,
): string {
  try {
    validatePack(envelope, publisherKeys, { threshold, host: nodeCryptoHost });
  } catch (error) {
    if (error instanceof PackValidationError) {
      return error.code;
    }
    return `not a PackValidationError: ${error instanceof Error ? error.message : typeof error}`;
  }
  return "accepted";
}

/** A mismatch line for a golden refusal case, or `undefined` when the SDK gives its expected code. */
function refusalMismatch(refusal: JsonObject): string | undefined {
  const id = stringMember(refusal.id, "refusals.json: id");
  const where = `case ${id}`;
  const publisherKeys = arrayMember(refusal.keys, `${where}: keys`).map((key) =>
    publisherKeyPair(key, where),
  );
  const threshold = integerMember(refusal.threshold, `${where}: threshold`);
  if (!isPlainObject(refusal.envelope)) {
    throw new TypeError(`${where}: envelope is not a JSON object`);
  }
  const envelope = new TextEncoder().encode(JSON.stringify(refusal.envelope));
  const expected = stringMember(refusal.expected_error, `${where}: expected_error`);

  const outcome = validationOutcome(envelope, publisherKeys, threshold);
  return outcome === expected ? undefined : `${where}: expected ${expected}, got ${outcome}`;
}

describe("Same typed errors on both hosts", () => {
  it("SDK refusal reproduces on the native verifier", () => {
    const mismatches = refusalCases()
      .map((refusal) => refusalMismatch(refusal))
      .filter((mismatch) => mismatch !== undefined);

    expect(mismatches).toEqual([]);
  });
});
