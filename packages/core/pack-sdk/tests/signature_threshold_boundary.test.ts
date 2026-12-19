// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decision G111 (G116 item 4): the largest threshold the verifier takes, 4294967295 (`u32::MAX`), passes
// the facade guard and reaches the wasm verifier, which refuses a one-key pack with
// `Trust.ThresholdNotMet`, not `Trust.Malformed.Shape`.

import { generateKeyPairSync } from "node:crypto";
import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { PackValidationError, signPack, validatePack } from "../src/index.ts";

const SAMPLE_PACK = new URL(
  "../../../../crates/core/pack/tests/golden/sample_pack.json",
  import.meta.url,
);

/** `u32::MAX`, the largest threshold the Rust verifier takes. */
const MAX_THRESHOLD = 4_294_967_295;

/** The `PackValidationError` code `validatePack` refused with, or how else it ended. */
function validationOutcome(run: () => void): string {
  try {
    run();
  } catch (error) {
    return error instanceof PackValidationError ? error.code : "not a PackValidationError";
  }
  return "accepted";
}

describe("Signature threshold upper boundary", () => {
  it("Threshold 4294967295 passes the facade guard and is refused by the verifier", () => {
    const ed25519 = generateKeyPairSync("ed25519");
    const mlDsa65 = generateKeyPairSync("ml-dsa-65");
    const envelope = signPack(new Uint8Array(readFileSync(SAMPLE_PACK)), [
      { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
    ]);
    const publicKeys = {
      ed25519: new Uint8Array(ed25519.publicKey.export({ format: "raw-public" })),
      mlDsa65: new Uint8Array(mlDsa65.publicKey.export({ format: "raw-public" })),
    };

    const outcome = validationOutcome(() => {
      validatePack(envelope, [publicKeys], { threshold: MAX_THRESHOLD });
    });

    expect(outcome).toBe("Trust.ThresholdNotMet");
  });
});
