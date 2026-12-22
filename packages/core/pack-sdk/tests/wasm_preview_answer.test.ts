// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// An answer of a preview export that is neither an `ok` of the expected shape nor an `error` with a
// code is a failure of the verifier: a plain `Error` that names the export, never a refusal with a
// code. The real exports cannot produce these answers, so they are handed to the readers directly.

import { describe, expect, it } from "vite-plus/test";

import { readAnswerPreview, readRequestText } from "../src/domain/wasm_preview_answer.ts";
import { endingOf, type JsonObject } from "./sample_previews.ts";

/** Answers that are wrong for both exports. */
const WRONG_ANSWERS: Record<string, unknown> = {
  "no object: null": null,
  "no object: undefined": undefined,
  "no object: a text": "ok",
  "neither member: empty": {},
  "neither member: a place alone": { at: "/kinds" },
  "error that is no text": { error: 5 },
  "error that is empty": { error: "" },
  "error with a place that is no text": { error: "Catalog.Shape", at: 5 },
  "error with an input that is no text": { error: "Input.Value", input: 5 },
};

const PREVIEW = { language: "en", refused: false, lines: [{ text: "a" }], fields: ["a"] };

/** `PREVIEW` without the member `name`. */
function previewWithout(name: string): JsonObject {
  return Object.fromEntries(Object.entries(PREVIEW).filter(([member]) => member !== name));
}

/** An `ok` whose only line is `line`. */
function answerWithLine(line: unknown): JsonObject {
  return { ok: { ...PREVIEW, lines: [line] } };
}

const WRONG_PREVIEWS: Record<string, unknown> = {
  "ok that is null": { ok: null },
  "ok that is a text": { ok: "a" },
  "no language": { ok: previewWithout("language") },
  "no refused": { ok: previewWithout("refused") },
  "no lines": { ok: previewWithout("lines") },
  "no fields": { ok: previewWithout("fields") },
  "language that is no text": { ok: { ...PREVIEW, language: 5 } },
  "refused that is no boolean": { ok: { ...PREVIEW, refused: "false" } },
  "lines that are no list": { ok: { ...PREVIEW, lines: {} } },
  "fields that are no list": { ok: { ...PREVIEW, fields: "a" } },
  "field that is no text": { ok: { ...PREVIEW, fields: ["a", 5] } },
  "line that is null": answerWithLine(null),
  "line that is a text": answerWithLine("a"),
  "line with no member": answerWithLine({}),
  "line whose text is no text": answerWithLine({ text: 5 }),
  "rows left out without shown": answerWithLine({ total: 11, from: "end" }),
  "rows left out without total": answerWithLine({ shown: 10, from: "end" }),
  "rows left out without from": answerWithLine({ shown: 10, total: 11 }),
  "shown that is no number": answerWithLine({ shown: "10", total: 11, from: "end" }),
  "total that is no number": answerWithLine({ shown: 10, total: "11", from: "end" }),
  "from of another word": answerWithLine({ shown: 10, total: 11, from: "middle" }),
};

const WRONG_REQUEST_TEXTS: Record<string, unknown> = {
  "ok that is null": { ok: null },
  "ok that is a number": { ok: 5 },
  "ok that is an object": { ok: {} },
};

/** How `read` ended for `answer`; for a throw, also whether its text names `exportName`. */
function endingFor(
  read: (answer: unknown) => unknown,
  answer: unknown,
  exportName: string,
): JsonObject {
  const { outcome, message } = endingOf(() => read(answer));
  return "thrown" in outcome ? { ...outcome, namesExport: message.includes(exportName) } : outcome;
}

/** How `read` ended for each of the `answers`, by the name of the answer. */
function outcomes(
  read: (answer: unknown) => unknown,
  answers: Record<string, unknown>,
  exportName: "previewAnswer" | "previewRequest",
): JsonObject {
  return Object.fromEntries(
    Object.entries(answers).map(([name, answer]) => [name, endingFor(read, answer, exportName)]),
  );
}

/** A plain `Error` that names the export, for each of the `answers`. */
function plainErrors(answers: Record<string, unknown>): JsonObject {
  const plain = { thrown: "Error", namesExport: true };
  return Object.fromEntries(Object.keys(answers).map((name) => [name, plain]));
}

describe("Wasm preview answer of an unexpected shape", () => {
  it("Unexpected answer of the answer preview export throws a plain Error", () => {
    const answers = { ...WRONG_ANSWERS, ...WRONG_PREVIEWS };

    expect(outcomes(readAnswerPreview, answers, "previewAnswer")).toStrictEqual(
      plainErrors(answers),
    );
  });

  it("Unexpected answer of the request preview export throws a plain Error", () => {
    const answers = { ...WRONG_ANSWERS, ...WRONG_REQUEST_TEXTS };

    expect(outcomes(readRequestText, answers, "previewRequest")).toStrictEqual(
      plainErrors(answers),
    );
  });
});
