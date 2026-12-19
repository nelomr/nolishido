#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the recorded Wycheproof mixed-order outcomes
// `crates/core/trust/tests/golden/wycheproof_acceptable.json` once (design.md "Formats" Wycheproof
// mixed-order outcomes, decision G95): the Ed25519 vectors of `third_party/wycheproof/ed25519_test.json`
// with result `acceptable` and the flag `MixedOrderPublicKey` (exactly 21), each measured through the
// wasm `verifySignature` export of `@nolishido/pack-sdk` with the Node host. The outcomes are recorded
// as measured, not interpreted. Fails when the vectors are not the expected 21, or when an `acceptable`
// vector carries neither `SmallOrderPublicKey` nor `MixedOrderPublicKey` (fail closed, G103.13).
// Refuses to overwrite an existing file. Not run by CI or tests.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { nodeCryptoHost } from "../packages/core/pack-sdk/src/adapters/node_crypto_host.ts";
import { verifySignature } from "../packages/core/pack-sdk/src/adapters/pack_verifier_wasm.ts";

const VECTORS = new URL("../third_party/wycheproof/ed25519_test.json", import.meta.url);
const OUTPUT = new URL(
  "../crates/core/trust/tests/golden/wycheproof_acceptable.json",
  import.meta.url,
);

/** The number of Ed25519 `acceptable` vectors with a mixed-order public key (design.md, G95). */
const EXPECTED_MIXED_ORDER_VECTORS = 21;

/** One Wycheproof Ed25519 vector with the public key of its group. */
interface Vector {
  readonly tcId: number;
  readonly flags: readonly string[];
  readonly msg: string;
  readonly sig: string;
  readonly result: string;
  readonly publicKey: string;
}

/** One recorded outcome (design.md "Formats" Wycheproof mixed-order outcomes). */
interface RecordedOutcome {
  readonly id: string;
  readonly tc_id: number;
  readonly accepted: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function recordMember(value: unknown, name: string): Record<string, unknown> {
  if (!isRecord(value)) {
    throw new TypeError(`${name} is not a JSON object`);
  }
  return value;
}

function arrayMember(value: unknown, name: string): readonly unknown[] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${name} is not a JSON array`);
  }
  return value;
}

function stringMember(value: unknown, name: string): string {
  if (typeof value !== "string") {
    throw new TypeError(`${name} is not a string`);
  }
  return value;
}

/** A Wycheproof test of the group whose public key is `publicKey`. */
function vectorOf(test: unknown, publicKey: string): Vector {
  const fields = recordMember(test, "test");
  const tcId = fields.tcId;
  if (typeof tcId !== "number") {
    throw new TypeError("tcId is not a number");
  }
  return {
    tcId,
    flags: arrayMember(fields.flags, `flags of tcId ${tcId}`).map((flag) =>
      stringMember(flag, `flag of tcId ${tcId}`),
    ),
    msg: stringMember(fields.msg, `msg of tcId ${tcId}`),
    sig: stringMember(fields.sig, `sig of tcId ${tcId}`),
    result: stringMember(fields.result, `result of tcId ${tcId}`),
    publicKey,
  };
}

/** The vectors of one test group. */
function groupVectors(group: unknown): Vector[] {
  const fields = recordMember(group, "test group");
  const key = recordMember(fields.publicKey, "publicKey");
  const publicKey = stringMember(key.pk, "publicKey.pk");
  return arrayMember(fields.tests, "tests").map((test) => vectorOf(test, publicKey));
}

/** Every vector of the Wycheproof Ed25519 file. */
function readVectors(): Vector[] {
  const file = recordMember(JSON.parse(readFileSync(VECTORS, "utf8")), "vector file");
  return arrayMember(file.testGroups, "testGroups").flatMap(groupVectors);
}

/** The `acceptable` vectors with a mixed-order key; fails on an unexpected `acceptable` vector or count. */
function mixedOrderVectors(vectors: readonly Vector[]): Vector[] {
  const acceptable = vectors.filter((vector) => vector.result === "acceptable");
  const unflagged = acceptable.filter(
    (vector) =>
      !vector.flags.includes("SmallOrderPublicKey") &&
      !vector.flags.includes("MixedOrderPublicKey"),
  );
  if (unflagged.length > 0) {
    const ids = unflagged.map((vector) => vector.tcId).join(", ");
    throw new Error(`acceptable vectors with neither order flag (tcId): ${ids}`);
  }
  const mixed = acceptable.filter((vector) => vector.flags.includes("MixedOrderPublicKey"));
  if (mixed.length !== EXPECTED_MIXED_ORDER_VECTORS) {
    throw new Error(
      `expected ${EXPECTED_MIXED_ORDER_VECTORS} mixed-order vectors, found ${mixed.length}`,
    );
  }
  return mixed;
}

/** The outcome of `vector` through the wasm `verifySignature` with the Node host. */
function measured(vector: Vector): RecordedOutcome {
  const accepted = verifySignature(
    "ed25519",
    Uint8Array.fromHex(vector.publicKey),
    Uint8Array.fromHex(vector.msg),
    Uint8Array.fromHex(vector.sig),
    nodeCryptoHost,
  );
  return { id: `ed25519-tc-${vector.tcId}`, tc_id: vector.tcId, accepted };
}

/** Writes the measured outcomes to `OUTPUT`, refusing to overwrite an existing file. */
function writeOutcomes(): void {
  if (existsSync(OUTPUT)) {
    console.error(
      `write-wycheproof-acceptable: ${fileURLToPath(OUTPUT)} already exists; refusing to overwrite it`,
    );
    process.exit(1);
  }
  const cases = mixedOrderVectors(readVectors()).map(measured);
  writeFileSync(OUTPUT, `${JSON.stringify({ cases }, null, 2)}\n`, { flag: "wx" });
  const accepted = cases.filter((outcome) => outcome.accepted).length;
  console.log(
    `write-wycheproof-acceptable: wrote ${cases.length} cases to ${fileURLToPath(OUTPUT)} ` +
      `(${accepted} accepted, ${cases.length - accepted} refused)`,
  );
}

parseArgs({ options: {}, strict: true });
writeOutcomes();
