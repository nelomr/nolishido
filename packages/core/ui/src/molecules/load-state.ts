// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What a screen knows of its data. The names are those of Pinia Colada, so its state is given as it is. */
export type LoadState<Value> =
  | {
      /** The data is not there yet. */
      readonly status: "pending";
    }
  | {
      /** The data could not be got. */
      readonly status: "error";
    }
  | {
      /** The data is there. */
      readonly status: "success";
      /** What was got. */
      readonly data: Value;
    };

/** The texts that every notice of a load shares. */
export interface LoadTexts {
  /** What is said while a load runs for long. */
  readonly loading: string;
  /** The name of the button that tries again. */
  readonly retry: string;
}
