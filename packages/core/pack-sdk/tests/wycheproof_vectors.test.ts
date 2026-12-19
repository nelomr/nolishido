// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirements "Same outcome on both signature adapters" and "Wycheproof outcome mapping"
// (pack-authoring, G94, G95), Node 26 host half: every pinned Wycheproof Ed25519 and ML-DSA-65 vector
// of `third_party/wycheproof/` is mapped into one test-vector type (design.md "Pack SDK and golden
// vectors" Mapping) and run by one generic runner through the wasm `verifySignature` export with
// `nodeCryptoHost` (G109). No vector is excluded: `valid` is accepted and `invalid` refused; Ed25519
// `acceptable` with `SmallOrderPublicKey` is refused; Ed25519 `acceptable` with `MixedOrderPublicKey`
// takes its outcome in `crates/core/trust/tests/golden/wycheproof_acceptable.json`; ML-DSA-65 with a
// non-empty `ctx` is refused whatever its result. Fail closed: a vector the mapping does not name, a
// mixed-order vector with no recorded outcome, a recorded outcome with no vector, or a file whose
// vectors are not its declared number of tests fails the mapping. The native half is
// `crates/core/trust/tests/wycheproof/`.

import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { nodeCryptoHost } from "../src/adapters/node_crypto_host.ts";
import { verifySignature } from "../src/adapters/pack_verifier_wasm.ts";
import { bytesFromLowercaseHex } from "./lowercase_hex.ts";

const ED25519_VECTORS = new URL(
  "../../../../third_party/wycheproof/ed25519_test.json",
  import.meta.url,
);
const ML_DSA_65_VECTORS = new URL(
  "../../../../third_party/wycheproof/mldsa_65_verify_test.json",
  import.meta.url,
);
const RECORDED_OUTCOMES = new URL(
  "../../../../crates/core/trust/tests/golden/wycheproof_acceptable.json",
  import.meta.url,
);

/** Ed25519 `acceptable` vectors with a small-order public key, tcId 152-159 (design.md Mapping). */
const SMALL_ORDER_VECTORS = 8;

/** ML-DSA-65 vectors with a non-empty context, the count design.md asserts (G95). */
const CONTEXT_VECTORS = 7;

/** The members a Wycheproof test may hold: any other member is refused. */
const TEST_MEMBERS = new Set(["tcId", "comment", "flags", "msg", "sig", "result", "ctx"]);

const RECORDED_OUTCOME_MEMBERS = ["id", "tc_id", "accepted"] as const;

type JsonObject = Record<string, unknown>;

type AlgorithmWireId = "ed25519" | "ml-dsa-65";

/** The mapping rule that gave a vector its expected outcome. */
type MappingRule =
  | "wycheproof-result"
  | "small-order-public-key"
  | "mixed-order-public-key"
  | "non-empty-context";

/** One signature check over a raw message and its expected outcome. */
interface TestVector {
  readonly id: string;
  readonly tcId: number;
  readonly comment: string;
  readonly alg: AlgorithmWireId;
  readonly publicKey: Uint8Array;
  readonly message: Uint8Array;
  readonly signature: Uint8Array;
  readonly rule: MappingRule;
  readonly accepted: boolean;
}

interface Mapping {
  readonly rule: MappingRule;
  readonly accepted: boolean;
}

/** One Wycheproof test; `ctx` is the ML-DSA context, absent from most tests. */
interface WycheproofTest {
  readonly tcId: number;
  readonly comment: string;
  readonly flags: readonly string[];
  readonly msg: string;
  readonly sig: string;
  readonly result: string;
  readonly ctx: string | undefined;
}

/** One group: the raw public key its tests verify against, and its tests. */
interface WycheproofGroup {
  readonly publicKey: Uint8Array;
  readonly tests: readonly WycheproofTest[];
}

function isPlainObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function objectMember(value: unknown, where: string): JsonObject {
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

function arrayMember(value: unknown, where: string): unknown[] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${where}: not an array`);
  }
  return value;
}

function integerMember(value: unknown, where: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) {
    throw new TypeError(`${where}: not a non-negative JSON integer`);
  }
  return value;
}

function booleanMember(value: unknown, where: string): boolean {
  if (typeof value !== "boolean") {
    throw new TypeError(`${where}: not a boolean`);
  }
  return value;
}

/** One Wycheproof test of `file`, refused when it holds a member the mapping does not know. */
function wycheproofTest(value: unknown, file: string): WycheproofTest {
  const fields = objectMember(value, `${file}: test`);
  const unknown = Object.keys(fields).filter((name) => !TEST_MEMBERS.has(name));
  const tcId = integerMember(fields.tcId, `${file}: tcId`);
  const where = `${file} tcId ${tcId}`;
  if (unknown.length > 0) {
    throw new Error(`${where}: unknown members ${unknown.join(", ")}`);
  }
  return {
    tcId,
    comment: stringMember(fields.comment, `${where}: comment`),
    flags: arrayMember(fields.flags, `${where}: flags`).map((flag) =>
      stringMember(flag, `${where}: flag`),
    ),
    msg: stringMember(fields.msg, `${where}: msg`),
    sig: stringMember(fields.sig, `${where}: sig`),
    result: stringMember(fields.result, `${where}: result`),
    ctx: fields.ctx === undefined ? undefined : stringMember(fields.ctx, `${where}: ctx`),
  };
}

/** The test groups of the Wycheproof file at `url`, refused unless it names `algorithm`. */
function vectorFile(url: URL, file: string, algorithm: string): JsonObject {
  const parsed = objectMember(JSON.parse(readFileSync(url, "utf8")), file);
  if (parsed.algorithm !== algorithm) {
    throw new Error(`${file}: algorithm ${String(parsed.algorithm)} is not ${algorithm}`);
  }
  return parsed;
}

/** The groups of `file`, each read by `group`; refused when its tests are not `numberOfTests`. */
function fileGroups(
  file: JsonObject,
  name: string,
  group: (value: JsonObject) => Uint8Array,
): WycheproofGroup[] {
  const groups = arrayMember(file.testGroups, `${name}: testGroups`).map((value) => {
    const fields = objectMember(value, `${name}: test group`);
    return {
      publicKey: group(fields),
      tests: arrayMember(fields.tests, `${name}: tests`).map((test) => wycheproofTest(test, name)),
    };
  });
  const read = groups.reduce((count, { tests }) => count + tests.length, 0);
  const declared = integerMember(file.numberOfTests, `${name}: numberOfTests`);
  if (read !== declared) {
    throw new Error(`${name}: read ${read} vectors, the file declares ${declared}`);
  }
  return groups;
}

/** The raw Ed25519 public key of a group of `ed25519_test.json`. */
function ed25519GroupKey(group: JsonObject): Uint8Array {
  const key = objectMember(group.publicKey, "ed25519_test.json: publicKey");
  if (group.type !== "EddsaVerify" || key.curve !== "edwards25519") {
    throw new Error("ed25519_test.json: a group is not an Ed25519 verify group");
  }
  return bytesFromLowercaseHex(stringMember(key.pk, "ed25519_test.json: publicKey.pk"));
}

/** The raw ML-DSA-65 public key of a group of `mldsa_65_verify_test.json`. */
function mlDsa65GroupKey(group: JsonObject): Uint8Array {
  if (group.type !== "MlDsaVerify") {
    throw new Error("mldsa_65_verify_test.json: a group is not an ML-DSA verify group");
  }
  return bytesFromLowercaseHex(
    stringMember(group.publicKey, "mldsa_65_verify_test.json: publicKey"),
  );
}

/**
 * The recorded outcome of each Ed25519 tcId; refused when the file holds no case, when a case holds
 * other members, when an id is not `ed25519-tc-<tc_id>` or when a tcId repeats.
 */
function recordedOutcomes(): Map<number, boolean> {
  const parsed = objectMember(
    JSON.parse(readFileSync(RECORDED_OUTCOMES, "utf8")),
    "wycheproof_acceptable.json",
  );
  expect(Object.keys(parsed), "wycheproof_acceptable.json: members").toEqual(["cases"]);
  const cases = arrayMember(parsed.cases, "wycheproof_acceptable.json: cases");
  expect(cases.length, "wycheproof_acceptable.json: cases").toBeGreaterThan(0);
  const outcomes = new Map<number, boolean>();
  for (const value of cases) {
    const entry = objectMember(value, "wycheproof_acceptable.json: case");
    expect(Object.keys(entry).toSorted(), "case members").toEqual(
      [...RECORDED_OUTCOME_MEMBERS].toSorted(),
    );
    const tcId = integerMember(entry.tc_id, "wycheproof_acceptable.json: tc_id");
    expect(entry.id, "case id").toBe(`ed25519-tc-${tcId}`);
    expect(outcomes.has(tcId), `duplicate case id ed25519-tc-${tcId}`).toBe(false);
    outcomes.set(tcId, booleanMember(entry.accepted, `ed25519-tc-${tcId}: accepted`));
  }
  return outcomes;
}

function resultMapping(test: WycheproofTest, file: string): Mapping {
  if (test.result === "valid" || test.result === "invalid") {
    return { rule: "wycheproof-result", accepted: test.result === "valid" };
  }
  throw new Error(`${file}: tcId ${test.tcId} result ${test.result} has no mapping`);
}

function ed25519Mapping(test: WycheproofTest, recorded: Map<number, boolean>): Mapping {
  if (test.ctx !== undefined) {
    throw new Error(`Ed25519 tcId ${test.tcId} carries a context`);
  }
  if (test.result !== "acceptable") {
    return resultMapping(test, "ed25519_test.json");
  }
  const smallOrder = test.flags.includes("SmallOrderPublicKey");
  const mixedOrder = test.flags.includes("MixedOrderPublicKey");
  if (smallOrder === mixedOrder) {
    throw new Error(
      `acceptable Ed25519 tcId ${test.tcId} carries ${test.flags.join(", ")}, not exactly one order flag`,
    );
  }
  if (smallOrder) {
    return { rule: "small-order-public-key", accepted: false };
  }
  const accepted = recorded.get(test.tcId);
  if (accepted === undefined) {
    throw new Error(`mixed-order Ed25519 tcId ${test.tcId} has no recorded outcome`);
  }
  recorded.delete(test.tcId);
  return { rule: "mixed-order-public-key", accepted };
}

function mlDsa65Mapping(test: WycheproofTest): Mapping {
  if (test.ctx !== undefined && test.ctx !== "") {
    return { rule: "non-empty-context", accepted: false };
  }
  return resultMapping(test, "mldsa_65_verify_test.json");
}

/** The test vectors of `groups` of algorithm `alg`, each given its outcome by `mapping`. */
function testVectors(
  alg: AlgorithmWireId,
  groups: readonly WycheproofGroup[],
  mapping: (test: WycheproofTest) => Mapping,
): TestVector[] {
  return groups.flatMap(({ publicKey, tests }) =>
    tests.map((test) => ({
      id: `${alg}-tc-${test.tcId}`,
      tcId: test.tcId,
      comment: test.comment,
      alg,
      publicKey,
      message: bytesFromLowercaseHex(test.msg),
      signature: bytesFromLowercaseHex(test.sig),
      ...mapping(test),
    })),
  );
}

/** Every pinned Wycheproof Ed25519 and ML-DSA-65 vector as a test vector. */
function wycheproofVectors(): TestVector[] {
  const recorded = recordedOutcomes();
  const ed25519File = vectorFile(ED25519_VECTORS, "ed25519_test.json", "EDDSA");
  const ed25519 = testVectors(
    "ed25519",
    fileGroups(ed25519File, "ed25519_test.json", ed25519GroupKey),
    (test) => ed25519Mapping(test, recorded),
  );
  if (recorded.size > 0) {
    throw new Error(
      `recorded mixed-order outcomes with no vector (tcId): ${[...recorded.keys()].join(", ")}`,
    );
  }
  const mlDsa65File = vectorFile(ML_DSA_65_VECTORS, "mldsa_65_verify_test.json", "ML-DSA-65");
  const mlDsa65 = testVectors(
    "ml-dsa-65",
    fileGroups(mlDsa65File, "mldsa_65_verify_test.json", mlDsa65GroupKey),
    mlDsa65Mapping,
  );
  return [...ed25519, ...mlDsa65];
}

/** Whether the verifier's signature check accepts `vector` with the Node 26 host. */
function hostOutcome(vector: TestVector): boolean {
  return verifySignature(
    vector.alg,
    vector.publicKey,
    vector.message,
    vector.signature,
    nodeCryptoHost,
  );
}

/** One line for each of `vectors` whose host outcome is not `expected` of it. */
function mismatches(
  vectors: readonly TestVector[],
  expected: (vector: TestVector) => boolean,
): string[] {
  return vectors
    .filter((vector) => hostOutcome(vector) !== expected(vector))
    .map(
      (vector) =>
        `${vector.id} (${vector.rule}, ${JSON.stringify(vector.comment)}): expected accepted = ${expected(vector)}`,
    );
}

function vectorsOf(vectors: readonly TestVector[], rule: MappingRule): TestVector[] {
  return vectors.filter((vector) => vector.rule === rule);
}

describe("Wycheproof outcome mapping", () => {
  it("Wycheproof vectors reach the same outcome on both adapters", () => {
    const vectors = wycheproofVectors();
    const smallOrder = vectorsOf(vectors, "small-order-public-key");
    expect(smallOrder.length, "small-order Ed25519 vectors").toBe(SMALL_ORDER_VECTORS);

    const mismatched = [
      ...mismatches(vectors, (vector) => vector.accepted),
      ...mismatches(smallOrder, () => false),
    ];

    expect(mismatched).toEqual([]);
  });

  it("Wycheproof vectors with a context are refused", () => {
    const withContext = vectorsOf(wycheproofVectors(), "non-empty-context");
    expect(withContext.length, "ML-DSA-65 vectors with a context").toBe(CONTEXT_VECTORS);

    const mismatched = mismatches(withContext, () => false);

    expect(mismatched).toEqual([]);
  });

  it("Mixed-order outcomes match the recorded file", () => {
    const recorded = recordedOutcomes();
    const mixedOrder = vectorsOf(wycheproofVectors(), "mixed-order-public-key");
    expect(
      mixedOrder.map((vector) => vector.tcId).toSorted((left, right) => left - right),
      "one recorded outcome per mixed-order vector",
    ).toEqual([...recorded.keys()].toSorted((left, right) => left - right));

    const mismatched = mismatches(mixedOrder, (vector) => recorded.get(vector.tcId) === true);

    expect(mismatched).toEqual([]);
  });
});
