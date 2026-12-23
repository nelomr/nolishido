// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What is told of an unexpected error. There is no field for its message, which can quote data. */
export interface ErrorReport {
  /** The kind: `TypeError`. */
  readonly name: string;
  /** Where it was caught: `vue-1`, `window`, `promise`, `load`. */
  readonly source: string;
  /** The place in the code: `index-BX3kQ1.js:1:20431`. */
  readonly at: string;
}

export interface ErrorReportPort {
  send(report: ErrorReport): Promise<void>;
}
