// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decisions and: the answer of the wasm `validatePack` export is an acceptance
// only as `{ ok: true }`; `{ error: <non-empty string> }` refuses with that code, and any other answer
// refuses with `Trust.Malformed.Shape` (fail closed). The real export cannot produce the other answers,
// so they are tested on the answer mapping directly.

import { describe, expect, it } from "vite-plus/test";

import { packRefusal, wasmAnswerCode } from "../src/domain/wasm_answer_code.ts";
import { PackValidationError } from "../src/index.ts";

/** The code of the refusal of `answer`, with the member `at` only when the error has it. */
function refusalOf(answer: unknown): Record<string, unknown> {
  const refusal = packRefusal(answer);
  if (!(refusal instanceof PackValidationError)) {
    return { returned: refusal };
  }
  const place = "at" in refusal ? { at: refusal.at } : {};
  return { code: refusal.code, ...place };
}

describe("Wasm validatePack answer maps to a refusal code", () => {
  it("Answer { ok: true } is an acceptance", () => {
    expect(wasmAnswerCode({ ok: true })).toBeNull();
  });

  it("Answer { error: <code> } refuses with that code", () => {
    expect(wasmAnswerCode({ error: "Trust.ThresholdNotMet" })).toBe("Trust.ThresholdNotMet");
  });

  it("Any other answer refuses with Trust.Malformed.Shape", () => {
    const answers: Record<string, unknown> = {
      "{ error: '' }": { error: "" },
      "{ error: 1 }": { error: 1 },
      "{ ok: false }": { ok: false },
      "{}": {},
      null: null,
      "a string": "ok",
      "{ ok: 'true' }": { ok: "true" },
    };

    const codes = Object.fromEntries(
      Object.entries(answers).map(([name, answer]) => [name, wasmAnswerCode(answer)]),
    );

    expect(codes).toEqual(
      Object.fromEntries(Object.keys(answers).map((name) => [name, "Trust.Malformed.Shape"])),
    );
  });

  it("Any error member wins over { ok: true }", () => {
    expect(wasmAnswerCode({ ok: true, error: "X" })).toBe("X");
  });
});

describe("Wasm validatePack answer maps to a refusal with its place", () => {
  it("Refusal has the code and the place of the answer", () => {
    const refusals = {
      "a place": refusalOf({ error: "Catalog.Reference", at: "/types/1/topic" }),
      "the whole catalog": refusalOf({ error: "Catalog.Limit", at: "" }),
      "no place": refusalOf({ error: "Trust.ThresholdNotMet" }),
      "a place that is no text": refusalOf({ error: "Catalog.Shape", at: 5 }),
    };

    expect(refusals).toStrictEqual({
      "a place": { code: "Catalog.Reference", at: "/types/1/topic" },
      "the whole catalog": { code: "Catalog.Limit", at: "" },
      "no place": { code: "Trust.ThresholdNotMet" },
      "a place that is no text": { code: "Catalog.Shape" },
    });
  });

  it("Answer that is no acceptance is a refusal", () => {
    const refusals = {
      "{}": refusalOf({}),
      null: refusalOf(null),
      "{ error: '' }": refusalOf({ error: "" }),
      "{ error: 5 }": refusalOf({ error: 5 }),
      "{ ok: false }": refusalOf({ ok: false }),
      "{ ok: true }": refusalOf({ ok: true }),
    };

    const malformed = { code: "Trust.Malformed.Shape" };
    expect(refusals).toStrictEqual({
      "{}": malformed,
      null: malformed,
      "{ error: '' }": malformed,
      "{ error: 5 }": malformed,
      "{ ok: false }": malformed,
      "{ ok: true }": { returned: null },
    });
  });
});
