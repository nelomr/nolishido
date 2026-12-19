// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirements "Signature checks through the host" and "Digest through the host" (pack-authoring): the
// wasm verifier asks the injected host for every signature check and SHA-256, and fails closed on a
// host answer that is not a synchronous boolean `true` or a `Uint8Array` of exactly 32 bytes (G99).

import { createHash, createPublicKey, verify, type AsymmetricKeyType } from "node:crypto";
import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import {
  PackValidationError,
  validatePack,
  type Host,
  type PublisherKeyPair,
} from "../src/index.ts";
import { bytesFromLowercaseHex } from "./lowercase_hex.ts";

const SIGNED_PACKS = new URL(
  "../../../../crates/core/pack/tests/golden/signed_packs.json",
  import.meta.url,
);

/** The accepted case of `signed_packs.json`: a correctly signed test pack. */
const ACCEPTED_CASE_ID = "sdk-signed-sample-pack";

/** What a validation ended in: `accepted`, the `PackValidationError` code, or what else was thrown. */
type ValidationOutcome = string;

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

/** A signature check answered normally by Node 26 `node:crypto` over the raw public key. */
function nodeSignatureCheck(
  asymmetricKeyType: AsymmetricKeyType,
): (publicKey: Uint8Array, message: Uint8Array, signature: Uint8Array) => boolean {
  return (publicKey, message, signature) =>
    verify(
      null,
      message,
      createPublicKey({ key: publicKey, format: "raw-public", asymmetricKeyType }),
      signature,
    );
}

function nodeSha256(data: Uint8Array): Uint8Array {
  return new Uint8Array(createHash("sha256").update(data).digest());
}

/** A test-local host on `node:crypto` that answers every check and digest normally. */
function workingHost(): Host {
  return {
    verifyEd25519: nodeSignatureCheck("ed25519"),
    verifyMlDsa65: nodeSignatureCheck("ml-dsa-65"),
    sha256: nodeSha256,
  };
}

/** How `validatePack` ended for `pack` with `host`. */
function validationOutcome(pack: SignedTestPack, host: Host): ValidationOutcome {
  try {
    validatePack(pack.envelope, pack.publisherKeys, { threshold: pack.threshold, host });
  } catch (error) {
    if (error instanceof PackValidationError) {
      return error.code;
    }
    return `not a PackValidationError: ${error instanceof Error ? error.message : typeof error}`;
  }
  return "accepted";
}

function thrownByHost(): never {
  throw new Error("host failure");
}

describe("Signature checks through the host", () => {
  it("Signature checks are answered by the injected host", () => {
    const pack = signedTestPack();
    const host = Object.assign(workingHost(), { verifyMlDsa65: () => false });

    expect(validationOutcome(pack, host)).toBe("Trust.ThresholdNotMet");
  });

  it("Failing host is refused", () => {
    const pack = signedTestPack();
    const failingAnswers = {
      throws: thrownByHost,
      "answers a promise": () => Promise.resolve(true),
      "answers 1": () => 1,
      'answers "true"': () => "true",
    };

    const outcomes = Object.fromEntries(
      Object.entries(failingAnswers).map(([name, answer]) => [
        name,
        validationOutcome(
          pack,
          Object.assign(workingHost(), { verifyEd25519: answer, verifyMlDsa65: answer }),
        ),
      ]),
    );

    expect(outcomes).toEqual({
      throws: "Trust.ThresholdNotMet",
      "answers a promise": "Trust.ThresholdNotMet",
      "answers 1": "Trust.ThresholdNotMet",
      'answers "true"': "Trust.ThresholdNotMet",
    });
  });
});

describe("Digest through the host", () => {
  it("Failing host digest is refused", () => {
    const pack = signedTestPack();
    const failingDigests = {
      throws: thrownByHost,
      "answers a promise": (data: Uint8Array) => Promise.resolve(nodeSha256(data)),
      "answers a plain array of 32 numbers": (data: Uint8Array) => Array.from(nodeSha256(data)),
      "answers 31 bytes": (data: Uint8Array) => nodeSha256(data).slice(0, 31),
    };

    const outcomes = Object.fromEntries(
      Object.entries(failingDigests).map(([name, digest]) => [
        name,
        validationOutcome(pack, Object.assign(workingHost(), { sha256: digest })),
      ]),
    );

    expect(outcomes).toEqual({
      throws: "Trust.DigestUnavailable",
      "answers a promise": "Trust.DigestUnavailable",
      "answers a plain array of 32 numbers": "Trust.DigestUnavailable",
      "answers 31 bytes": "Trust.DigestUnavailable",
    });
  });
});
