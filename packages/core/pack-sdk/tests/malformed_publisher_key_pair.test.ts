// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decision G106.3 (G119): the wasm verifier refuses a publisher key pair entry that is not an object,
// lacks a member, or holds a member that is not a `Uint8Array`, with `Trust.Malformed.Shape`. The
// `validatePack` facade's TS types stop such entries, so the test calls the wasm verifier adapter as
// plain JS would.

import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { nodeCryptoHost } from "../src/adapters/node_crypto_host.ts";
import { validatePackInWasm } from "../src/adapters/pack_verifier_wasm.ts";
import { PackValidationError, type PublisherKeyPair } from "../src/index.ts";
import { bytesFromLowercaseHex } from "./lowercase_hex.ts";

const SIGNED_PACKS = new URL(
  "../../../../crates/core/pack/tests/golden/signed_packs.json",
  import.meta.url,
);

/** The accepted case of `signed_packs.json`: a correctly signed test pack. */
const ACCEPTED_CASE_ID = "sdk-signed-sample-pack";

/** A correctly signed test pack with its publisher keys and threshold. */
interface SignedTestPack {
  readonly envelope: Uint8Array;
  readonly publisherKeys: readonly PublisherKeyPair[];
  readonly threshold: number;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function objectMember(value: unknown, where: string): Record<string, unknown> {
  if (!isPlainObject(value)) {
    throw new TypeError(`${where}: not a JSON object`);
  }
  return value;
}

function stringMember(value: unknown, where: string): string {
  if (typeof value !== "string") {
    throw new TypeError(`${where}: not a string`);
  }
  return value;
}

function publisherKeyPair(value: unknown): PublisherKeyPair {
  const key = objectMember(value, "key");
  return {
    ed25519: bytesFromLowercaseHex(stringMember(key.ed25519_hex, "key ed25519_hex")),
    mlDsa65: bytesFromLowercaseHex(stringMember(key.ml_dsa_65_hex, "key ml_dsa_65_hex")),
  };
}

/** The golden accepted signed pack, its envelope as the compact JSON bytes the verifier reads. */
function signedTestPack(): SignedTestPack {
  const golden = objectMember(JSON.parse(readFileSync(SIGNED_PACKS, "utf8")), "signed_packs.json");
  if (!Array.isArray(golden.cases)) {
    throw new TypeError("signed_packs.json: cases is not an array");
  }
  const accepted = golden.cases
    .map((entry) => objectMember(entry, "signed_packs.json case"))
    .find((entry) => entry.id === ACCEPTED_CASE_ID);
  if (accepted === undefined || accepted.expected !== "accepted") {
    throw new Error(`signed_packs.json: no accepted case ${ACCEPTED_CASE_ID}`);
  }
  if (!Array.isArray(accepted.keys) || typeof accepted.threshold !== "number") {
    throw new TypeError(`${ACCEPTED_CASE_ID}: keys or threshold malformed`);
  }
  return {
    envelope: new TextEncoder().encode(JSON.stringify(objectMember(accepted.envelope, "envelope"))),
    publisherKeys: accepted.keys.map((key) => publisherKeyPair(key)),
    threshold: accepted.threshold,
  };
}

/**
 * How `validatePackInWasm` ended for `pack` with its golden key pairs followed by `malformedEntry`:
 * `accepted`, the `PackValidationError` code, or what else was thrown. Called through `Reflect.apply`,
 * as plain JS would, so the malformed entry reaches the wasm verifier untyped.
 */
function outcomeWithEntry(pack: SignedTestPack, malformedEntry: unknown): string {
  const keyPairs: readonly unknown[] = [...pack.publisherKeys, malformedEntry];
  try {
    Reflect.apply(validatePackInWasm, undefined, [
      pack.envelope,
      keyPairs,
      pack.threshold,
      nodeCryptoHost,
    ]);
  } catch (error) {
    if (error instanceof PackValidationError) {
      return error.code;
    }
    return `not a PackValidationError: ${error instanceof Error ? error.message : typeof error}`;
  }
  return "accepted";
}

describe("Wasm verifier refuses a malformed publisher key pair (G106.3)", () => {
  it("Malformed publisher key pair entry is refused with Trust.Malformed.Shape", () => {
    const pack = signedTestPack();
    const [golden] = pack.publisherKeys;
    if (golden === undefined) {
      throw new Error(`${ACCEPTED_CASE_ID}: no publisher key`);
    }
    const malformedEntries: Record<string, unknown> = {
      "not an object: a string": "not a key pair",
      "not an object: null": null,
      "missing member: no mlDsa65": { ed25519: golden.ed25519 },
      "missing member: no ed25519": { mlDsa65: golden.mlDsa65 },
      "not a Uint8Array: ed25519 as a plain array": {
        ed25519: Array.from(golden.ed25519),
        mlDsa65: golden.mlDsa65,
      },
      "not a Uint8Array: mlDsa65 as a plain array": {
        ed25519: golden.ed25519,
        mlDsa65: Array.from(golden.mlDsa65),
      },
    };

    const outcomes = Object.fromEntries(
      Object.entries(malformedEntries).map(([name, entry]) => [
        name,
        outcomeWithEntry(pack, entry),
      ]),
    );

    expect(outcomes).toEqual(
      Object.fromEntries(
        Object.keys(malformedEntries).map((name) => [name, "Trust.Malformed.Shape"]),
      ),
    );
  });
});
