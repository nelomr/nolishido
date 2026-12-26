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

/** The characters that embed, override or isolate the direction of a text. */
const DIRECTION_CHARACTERS = /[\u202A-\u202E\u2066-\u2069]/;

/**
 * Whether a text has a character that could close the isolate around it, and so change the order of
 * what is beside it.
 */
export function hasDirectionCharacters(text: string): boolean {
  return DIRECTION_CHARACTERS.test(text);
}
