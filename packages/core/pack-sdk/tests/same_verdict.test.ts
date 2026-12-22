// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Same verdict in the SDK and the app" (pack-authoring): the SDK accepts and refuses the
// patterns that the native code does, although a compiled pattern takes a different size in each.

import { describe, expect, it } from "vite-plus/test";

import { previewRequest } from "../src/index.ts";
import {
  acceptedRequest,
  objectValue,
  outcomeOf,
  sampleCatalogWith,
  samplePatterns,
  type JsonObject,
  type PatternCase,
} from "./sample_previews.ts";

/** The sample catalog with `pattern` in the kind `date`, without its example. */
function catalogWithPattern(pattern: string): Uint8Array {
  return sampleCatalogWith((sample) => {
    const date = objectValue(objectValue(sample.kinds).date);
    date.pattern = pattern;
    delete date.example;
  });
}

/** A catalog that is accepted gives `request`; a refusal is at the pattern. */
function expectedVerdict({ code }: PatternCase, request: string): JsonObject {
  return code === undefined
    ? { returned: request }
    : { thrown: "PreviewError", code, at: "/kinds/date/pattern" };
}

describe("Same verdict in the SDK and the app", () => {
  it("Pattern at the limit and over it", () => {
    const cases = samplePatterns();
    const request = acceptedRequest();

    const verdicts = cases.map(({ pattern }) => ({
      pattern,
      outcome: outcomeOf(() => previewRequest(catalogWithPattern(pattern), request)),
    }));

    expect(verdicts).toStrictEqual(
      cases.map((entry) => ({
        pattern: entry.pattern,
        outcome: expectedVerdict(entry, request.request),
      })),
    );
  });
});
