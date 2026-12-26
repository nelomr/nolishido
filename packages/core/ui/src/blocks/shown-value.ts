// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What a value is: a number, a text, or words that say that there is none. */
export type ValueForm = "number" | "text" | "missing";

/** A value as it is shown: the text that came, and its form. */
export interface ShownValue {
  readonly text: string;
  readonly form: ValueForm;
}
