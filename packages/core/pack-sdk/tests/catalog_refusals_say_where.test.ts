// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Catalog refusals say where" (pack-authoring): a catalog refusal of the SDK carries its
// stable code and its place in the catalog, which holds no hidden character.

import { describe, expect, it } from "vite-plus/test";

import { previewRequest } from "../src/index.ts";
import {
  acceptedRequest,
  bytes,
  endingOf,
  outcomeOf,
  SAMPLE_CATALOG_TEXT,
  sampleCatalogWith,
  sampleFaults,
  type FaultCase,
} from "./sample_previews.ts";

/** Control and format characters, the line breaks of a stack apart. */
const HIDDEN_CHARACTERS = /(?!\n)[\p{Cc}\p{Cf}]/gu;

/** The sample catalog with the one replacement of `fault`, taken literally. */
function faultyCatalog(fault: FaultCase): Uint8Array {
  return bytes(SAMPLE_CATALOG_TEXT.replace(fault.find, () => fault.replace));
}

function expectedRefusal(fault: FaultCase): Record<string, string> {
  return { thrown: "PreviewError", code: fault.code, at: fault.at };
}

describe("Catalog refusals say where", () => {
  it("Place of a fault", () => {
    const faults = sampleFaults().slice(0, 3);
    const request = acceptedRequest();

    const refusals = faults.map((fault) => ({
      fault: fault.replace,
      outcome: outcomeOf(() => previewRequest(faultyCatalog(fault), request)),
    }));

    expect(refusals).toStrictEqual(
      faults.map((fault) => ({ fault: fault.replace, outcome: expectedRefusal(fault) })),
    );
  });

  it("Refused key does not reach the terminal raw", () => {
    const faults = sampleFaults().slice(3);
    const request = acceptedRequest();

    const refusals = faults.map((fault) => {
      const { outcome, texts } = endingOf(() => previewRequest(faultyCatalog(fault), request));
      const hidden = texts.flatMap((text) => text.match(HIDDEN_CHARACTERS) ?? []);
      return { fault: fault.replace, outcome, hidden };
    });

    expect(refusals).toStrictEqual(
      faults.map((fault) => ({
        fault: fault.replace,
        outcome: expectedRefusal(fault),
        hidden: [],
      })),
    );
  });

  it("Whole catalog is the place", () => {
    const catalog = sampleCatalogWith((sample) => {
      sample.more = Array<number>(100_000).fill(0);
    });

    const outcome = outcomeOf(() => previewRequest(catalog, acceptedRequest()));

    expect(outcome).toStrictEqual({ thrown: "PreviewError", code: "Catalog.Limit", at: "" });
  });
});
