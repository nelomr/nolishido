// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What a preview refusal says beside its code. */
type PreviewErrorDetails = {
  readonly at?: string | undefined;
  readonly input?: string | undefined;
};

/**
 * A preview refused by the native code, carrying its stable error code. `at` and `input` are members of
 * the error only when there is one; an empty `at` is a place, the whole catalog.
 */
export class PreviewError extends Error {
  /** The stable code (for example `Input.Value`). */
  readonly code: string;
  /** The place of a catalog fault: a line and column, or the JSON Pointer of the member. */
  declare readonly at?: string;
  /** The name of the refused input, as the question type declares it. */
  declare readonly input?: string;

  constructor(code: string, details: PreviewErrorDetails = {}) {
    super(`preview refused: ${code}`);
    this.name = "PreviewError";
    this.code = code;
    if (details.at !== undefined) {
      this.at = details.at;
    }
    if (details.input !== undefined) {
      this.input = details.input;
    }
  }
}
