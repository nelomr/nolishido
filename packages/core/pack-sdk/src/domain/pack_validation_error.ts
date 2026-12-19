// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** A pack refused by the verifier, carrying the stable error code the wasm export answered (G90). */
export class PackValidationError extends Error {
  /** The G90 code, exactly as the wasm export answered it (for example `Trust.ThresholdNotMet`). */
  readonly code: string;

  constructor(code: string) {
    super(`pack refused: ${code}`);
    this.name = "PackValidationError";
    this.code = code;
  }
}
