// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { PreviewError } from "./preview_error.ts";
import { memberOf } from "./wasm_answer_code.ts";

/** One line of an answer: a text, or how many rows of a list are shown and from which end. */
export type AnswerLine =
  | { readonly text: string }
  | { readonly shown: number; readonly total: number; readonly from: "start" | "end" };

/** The answer of a question type, as the app renders it. */
export type AnswerPreview = {
  readonly language: string;
  readonly refused: boolean;
  readonly lines: readonly AnswerLine[];
  /** The paths of the response the answer reads. */
  readonly fields: readonly string[];
};

type ExportName = "previewAnswer" | "previewRequest";

/** The error of an answer of no expected shape: the verifier failed, so no code would be true. */
function unexpectedAnswer(exportName: ExportName): Error {
  return new Error(`unexpected answer of ${exportName}`);
}

function isOptionalText(value: unknown): value is string | undefined {
  return value === undefined || typeof value === "string";
}

/** The error to throw for an `answer` that has the member `error`, whose value is `code`. */
function refusalError(answer: unknown, code: unknown, exportName: ExportName): Error {
  const at = memberOf(answer, "at");
  const input = memberOf(answer, "input");
  if (typeof code !== "string" || code === "" || !isOptionalText(at) || !isOptionalText(input)) {
    return unexpectedAnswer(exportName);
  }
  return new PreviewError(code, { at, input });
}

/** The member `ok` of `answer`; throws when the answer is a refusal. */
function acceptedValue(answer: unknown, exportName: ExportName): unknown {
  const code = memberOf(answer, "error");
  if (code !== undefined) {
    throw refusalError(answer, code, exportName);
  }
  return memberOf(answer, "ok");
}

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function rowsLeftOutOf(value: unknown): AnswerLine | undefined {
  const shown = memberOf(value, "shown");
  const total = memberOf(value, "total");
  const from = memberOf(value, "from");
  if (typeof shown !== "number" || typeof total !== "number") {
    return undefined;
  }
  return from === "start" || from === "end" ? { shown, total, from } : undefined;
}

function lineOf(value: unknown): AnswerLine | undefined {
  const text = textOf(memberOf(value, "text"));
  return text === undefined ? rowsLeftOutOf(value) : { text };
}

/** The items of the list `value`, each read by `itemOf`; nothing when one cannot be read. */
function listOf<Item>(
  value: unknown,
  itemOf: (item: unknown) => Item | undefined,
): Item[] | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }
  const items = value.map((item: unknown) => itemOf(item));
  return items.every((item): item is Item => item !== undefined) ? items : undefined;
}

function previewOf(value: unknown): AnswerPreview | undefined {
  const language = textOf(memberOf(value, "language"));
  const refused = memberOf(value, "refused");
  const lines = listOf(memberOf(value, "lines"), lineOf);
  const fields = listOf(memberOf(value, "fields"), textOf);
  if (language === undefined || typeof refused !== "boolean" || !lines || !fields) {
    return undefined;
  }
  return { language, refused, lines, fields };
}

/** The preview of what the `previewAnswer` export answered; a refusal is thrown as `PreviewError`. */
export function readAnswerPreview(answer: unknown): AnswerPreview {
  const preview = previewOf(acceptedValue(answer, "previewAnswer"));
  if (preview === undefined) {
    throw unexpectedAnswer("previewAnswer");
  }
  return preview;
}

/** The request text of what the `previewRequest` export answered; a refusal is thrown as `PreviewError`. */
export function readRequestText(answer: unknown): string {
  const text = textOf(acceptedValue(answer, "previewRequest"));
  if (text === undefined) {
    throw unexpectedAnswer("previewRequest");
  }
  return text;
}
