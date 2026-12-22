// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { PackValidationError } from "./pack_validation_error.ts";

/** The member `name` of `value`; `undefined` when `value` is no object. */
export function memberOf(value: unknown, name: string): unknown {
  return typeof value === "object" && value !== null ? Reflect.get(value, name) : undefined;
}

/** The code of an answer that is neither `{ ok: true }` nor `{ error: <non-empty string> }`. */
const UNEXPECTED_ANSWER_CODE = "Trust.Malformed.Shape";

/**
 * The refusal code of the wasm export's `answer`, `null` only for `{ ok: true }`: the code of
 * `{ error: <non-empty string> }`, and `Trust.Malformed.Shape` for any other answer (fail closed).
 */
export function wasmAnswerCode(answer: unknown): string | null {
  if (typeof answer !== "object" || answer === null) {
    return UNEXPECTED_ANSWER_CODE;
  }
  if ("error" in answer) {
    return typeof answer.error === "string" && answer.error !== ""
      ? answer.error
      : UNEXPECTED_ANSWER_CODE;
  }
  return "ok" in answer && answer.ok === true ? null : UNEXPECTED_ANSWER_CODE;
}

/** The refusal of the wasm export's `answer`, with its code and place; `null` when it is accepted. */
export function packRefusal(answer: unknown): PackValidationError | null {
  const code = wasmAnswerCode(answer);
  if (code === null) {
    return null;
  }
  const at = memberOf(answer, "at");
  return new PackValidationError(code, typeof at === "string" ? at : undefined);
}
