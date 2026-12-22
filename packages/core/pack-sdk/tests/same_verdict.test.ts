// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Same verdict in the SDK and the app" (pack-authoring): the SDK accepts and refuses the
// patterns that the native code does, although a compiled pattern takes a different size in each.

import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { PackValidationError, signPack, validatePack } from "../src/index.ts";
import {
  bytes,
  objectValue,
  SAMPLE_CATALOG_TEXT,
  samplePatterns,
  type JsonObject,
  type PatternCase,
} from "./sample_previews.ts";

const SAMPLE_PACK_TEXT = readFileSync(
  new URL("../../../../crates/core/pack/tests/golden/sample_pack.json", import.meta.url),
  "utf8",
);

/** The sample catalog with `pattern` in the kind `date`, without its example. */
function catalogWithPattern(pattern: string): JsonObject {
  const catalog = objectValue(JSON.parse(SAMPLE_CATALOG_TEXT));
  const date = objectValue(objectValue(catalog.kinds).date);
  date.pattern = pattern;
  delete date.example;
  return catalog;
}

function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

/** What `validatePack` says of the sample pack with `catalog`, signed with keys made in memory. */
function verdictOnPackWith(catalog: JsonObject): JsonObject {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  const manifest = { ...objectValue(JSON.parse(SAMPLE_PACK_TEXT)), catalog };
  const envelope = signPack(bytes(JSON.stringify(manifest)), [
    { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
  ]);
  const publicKeys = {
    ed25519: rawPublicKey(ed25519.publicKey),
    mlDsa65: rawPublicKey(mlDsa65.publicKey),
  };
  try {
    validatePack(envelope, [publicKeys]);
  } catch (error) {
    if (error instanceof PackValidationError) {
      return { code: error.code, at: error.at };
    }
    throw error;
  }
  return { code: "accepted" };
}

/** A refusal is at the pattern. */
function expectedVerdict({ code }: PatternCase): JsonObject {
  return code === undefined ? { code: "accepted" } : { code, at: "/kinds/date/pattern" };
}

describe("Same verdict in the SDK and the app", () => {
  it("Pattern at the limit and over it", () => {
    const cases = samplePatterns();

    const verdicts = cases.map(({ pattern }) => ({
      pattern,
      verdict: verdictOnPackWith(catalogWithPattern(pattern)),
    }));

    expect(verdicts).toStrictEqual(
      cases.map((entry) => ({ pattern: entry.pattern, verdict: expectedVerdict(entry) })),
    );
  });
});
