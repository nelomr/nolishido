// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// `PreviewError` is public API; a caller sees its `name` `PreviewError` and a `message` that contains
// the refusal `code`.

import { describe, expect, it } from "vite-plus/test";

import { PreviewError, previewRequest } from "../src/index.ts";
import { bytes, SAMPLE_CATALOG_TEXT } from "./sample_previews.ts";

/** What the request preview of `branch-loans` with no input threw, or `undefined` when it returned. */
function thrownWithoutInputs(): unknown {
  try {
    previewRequest(bytes(SAMPLE_CATALOG_TEXT), { type: "branch-loans", inputs: {} });
  } catch (error) {
    return error;
  }
  return undefined;
}

describe("PreviewError is public API", () => {
  it("Refusal names PreviewError and its message carries the code", () => {
    const error = thrownWithoutInputs();

    expect(error).toBeInstanceOf(PreviewError);
    const { name, message } = error instanceof Error ? error : { name: "", message: "" };
    expect({ name, carriesCode: message.includes("Input.Missing") }).toEqual({
      name: "PreviewError",
      carriesCode: true,
    });
  });
});
