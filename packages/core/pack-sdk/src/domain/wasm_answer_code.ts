// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The code of an answer that is neither `{ ok: true }` nor `{ error: <non-empty string> }` (G110). */
const UNEXPECTED_ANSWER_CODE = "Trust.Malformed.Shape";

/**
 * The refusal code of the wasm export's `answer`, `null` only for `{ ok: true }`: the code of
 * `{ error: <non-empty string> }`, and `Trust.Malformed.Shape` for any other answer (fail closed, G108,
 * G110).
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
