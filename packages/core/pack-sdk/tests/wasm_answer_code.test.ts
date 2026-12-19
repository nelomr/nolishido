// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decisions G108 and G110 (G116 item 1): the answer of the wasm `validatePack` export is an acceptance
// only as `{ ok: true }`; `{ error: <non-empty string> }` refuses with that code, and any other answer
// refuses with `Trust.Malformed.Shape` (fail closed). The real export cannot produce the other answers,
// so they are tested on the answer mapping directly.

import { describe, expect, it } from "vite-plus/test";

import { wasmAnswerCode } from "../src/domain/wasm_answer_code.ts";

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
