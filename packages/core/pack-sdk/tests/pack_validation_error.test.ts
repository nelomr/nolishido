// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decisions G91 and G109 (G116 item 3): `PackValidationError` is public API; a caller sees its `name`
// `PackValidationError` and a `message` that contains the refusal `code`.

import { describe, expect, it } from "vite-plus/test";

import { PackValidationError, validatePack } from "../src/index.ts";

/** What `validatePack` threw for `envelope` with `threshold`, or `undefined` when it returned. */
function thrownBy(envelope: Uint8Array, threshold: number): unknown {
  try {
    validatePack(envelope, [], { threshold });
  } catch (error) {
    return error;
  }
  return undefined;
}

describe("PackValidationError is public API", () => {
  it("Refusal names PackValidationError and its message carries the code", () => {
    const error = thrownBy(new Uint8Array(), 0);

    expect(error).toBeInstanceOf(PackValidationError);
    const { name, message } = error instanceof Error ? error : { name: "", message: "" };
    expect({ name, carriesCode: message.includes("Trust.Malformed.Shape") }).toEqual({
      name: "PackValidationError",
      carriesCode: true,
    });
  });
});
