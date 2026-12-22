// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Values cannot change the route" (catalog-inputs): a request resolved by a WHATWG URL
// parser keeps the host, the number of segments of its route and its one parameter, whatever the value.

import { describe, expect, it } from "vite-plus/test";

import { previewRequest } from "../src/index.ts";
import { arrayValue, objectValue, sampleCatalogWith } from "./sample_previews.ts";

/** Values that try to change the host, the path, the query or the fragment. */
const HOSTILE_VALUES = [
  "%2e%2e",
  "\\evil.example",
  "//evil.example/x",
  "a/../b",
  "x&y=1#z",
] as const;

/**
 * The sample catalog whose `branch-loans` takes any character, in its path input `branch` and in a
 * query input `note`.
 */
function catalogOfAnyCharacter(): Uint8Array {
  return sampleCatalogWith((sample) => {
    objectValue(sample.kinds).anything = {
      is: "pattern",
      pattern: ".+",
      hint: { en: "Any text" },
    };
    const inputs = arrayValue(objectValue(arrayValue(sample.types)[0]).inputs);
    objectValue(inputs[0]).kind = "anything";
    inputs.push({
      name: "note",
      kind: "anything",
      required: false,
      description: { en: "A note" },
      send: { in: "query", name: "note" },
    });
  });
}

describe("Values cannot change the route", () => {
  it("Resolved request keeps its host and segments", () => {
    const catalog = catalogOfAnyCharacter();

    const resolved = HOSTILE_VALUES.map((value) => {
      const request = previewRequest(catalog, {
        type: "branch-loans",
        inputs: { branch: value, note: value },
      });
      const url = new URL(request, "https://api.example.org");
      return {
        value,
        host: url.host,
        segments: url.pathname.split("/").slice(1).length,
        parameters: [...url.searchParams],
      };
    });

    expect(resolved).toStrictEqual(
      HOSTILE_VALUES.map((value) => ({
        value,
        host: "api.example.org",
        segments: 4,
        parameters: [["note", value]],
      })),
    );
  });
});
