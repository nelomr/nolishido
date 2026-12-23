// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What a screen knows of its data. The names are those of Pinia Colada, so its state is given as it is. */
export type LoadState<Value> =
  | { readonly status: "pending" }
  | { readonly status: "error" }
  | { readonly status: "success"; readonly data: Value };

/** The texts that every notice of a load shares. */
export interface LoadTexts {
  readonly loading: string;
  readonly retry: string;
}
