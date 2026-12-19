// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Shared golden vectors" (pack-authoring): the TypeScript half of the golden vectors the
// Rust trust crate also runs, read with the same strictness as its runners.

import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { preAuthenticationEncoding } from "../src/domain/pae.ts";
import { computeKeyId } from "../src/index.ts";
import { bytesFromLowercaseHex, lowercaseHexFromBytes } from "./lowercase_hex.ts";

const PAE_VECTORS = new URL("../../../../crates/core/trust/tests/golden/pae.json", import.meta.url);

const PAE_CASE_MEMBERS = ["id", "payload_type", "payload_hex", "pae_hex"] as const;

const KEY_ID_VECTORS = new URL(
  "../../../../crates/core/trust/tests/golden/key_id.json",
  import.meta.url,
);

const KEY_ID_CASE_MEMBERS = ["id", "ed25519_hex", "ml_dsa_65_hex", "key_id"] as const;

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

/** The `cases` of a golden vector file `{"cases": [...]}`: non-empty, each a JSON object. */
function goldenCases(file: URL, name: string): unknown[] {
  const parsed: unknown = JSON.parse(readFileSync(file, "utf8"));
  const { cases } = exactMembers(parsed, ["cases"], name);
  if (!Array.isArray(cases)) {
    throw new TypeError(`${name}: cases is not an array`);
  }
  expect(cases.length, `${name} holds no case`).toBeGreaterThan(0);
  return cases;
}

/** The case id, refused when an earlier case of the same file already used it. */
function uniqueId(value: unknown, seen: Set<string>, name: string): string {
  const id = stringMember(value, `${name}: id`);
  expect(seen.has(id), `duplicate case id ${id}`).toBe(false);
  seen.add(id);
  return id;
}

describe("Shared golden vectors", () => {
  it("Pre-authentication encoding matches the golden vector", () => {
    const ids = new Set<string>();
    const mismatches: string[] = [];

    for (const entry of goldenCases(PAE_VECTORS, "pae.json")) {
      const pae = exactMembers(entry, PAE_CASE_MEMBERS, "pae.json case");
      const id = uniqueId(pae.id, ids, "pae.json");
      const payloadType = stringMember(pae.payload_type, `case ${id}: payload_type`);
      const payload = bytesFromLowercaseHex(
        stringMember(pae.payload_hex, `case ${id}: payload_hex`),
      );
      const expectedHex = stringMember(pae.pae_hex, `case ${id}: pae_hex`);
      bytesFromLowercaseHex(expectedHex);

      const actualHex = lowercaseHexFromBytes(preAuthenticationEncoding(payloadType, payload));
      if (actualHex !== expectedHex) {
        mismatches.push(`case ${id}: expected ${expectedHex}, got ${actualHex}`);
      }
    }

    expect(mismatches).toEqual([]);
  });

  it("SDK key id matches the golden vector", () => {
    const ids = new Set<string>();
    const mismatches: string[] = [];

    for (const entry of goldenCases(KEY_ID_VECTORS, "key_id.json")) {
      const keyIdCase = exactMembers(entry, KEY_ID_CASE_MEMBERS, "key_id.json case");
      const id = uniqueId(keyIdCase.id, ids, "key_id.json");
      const ed25519 = bytesFromLowercaseHex(
        stringMember(keyIdCase.ed25519_hex, `case ${id}: ed25519_hex`),
      );
      const mlDsa65 = bytesFromLowercaseHex(
        stringMember(keyIdCase.ml_dsa_65_hex, `case ${id}: ml_dsa_65_hex`),
      );
      const expectedKeyId = stringMember(keyIdCase.key_id, `case ${id}: key_id`);
      bytesFromLowercaseHex(expectedKeyId);

      const actualKeyId = computeKeyId(ed25519, mlDsa65);
      if (actualKeyId !== expectedKeyId) {
        mismatches.push(`case ${id}: expected ${expectedKeyId}, got ${actualKeyId}`);
      }
    }

    expect(mismatches).toEqual([]);
  });
});
