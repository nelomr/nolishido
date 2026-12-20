// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Pack SDK signs an envelope of any payload type" (pack-authoring): the SDK signs given
// payload bytes under the given payload type, which the envelope keeps.

import { generateKeyPairSync } from "node:crypto";

import { describe, expect, it } from "vite-plus/test";

import { signEnvelope } from "../src/index.ts";

const TIMESTAMP_PAYLOAD_TYPE = "application/vnd.nolishido.timestamp+json";

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The signed envelope `signed` parsed from its UTF-8 JSON bytes. */
function parsedEnvelope(signed: Uint8Array): Record<string, unknown> {
  expect(signed.length, "signed envelope bytes").toBeGreaterThan(0);
  const parsed: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(signed));
  if (!isPlainObject(parsed)) {
    throw new TypeError("envelope: not a JSON object");
  }
  return parsed;
}

describe("Pack SDK signs an envelope of any payload type", () => {
  it("Signed envelope keeps the given payload type", () => {
    const payload = new TextEncoder().encode("test timestamp payload");
    const ed25519 = generateKeyPairSync("ed25519");
    const mlDsa65 = generateKeyPairSync("ml-dsa-65");

    const signed = signEnvelope(TIMESTAMP_PAYLOAD_TYPE, payload, [
      { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
    ]);

    const envelope = parsedEnvelope(signed);
    expect(envelope.payloadType).toBe(TIMESTAMP_PAYLOAD_TYPE);
    if (typeof envelope.payload !== "string") {
      throw new TypeError("envelope: payload is not a string");
    }
    expect(Uint8Array.fromBase64(envelope.payload, { lastChunkHandling: "strict" })).toEqual(
      payload,
    );
  });
});
