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

/** A sign at most, and then digits, their separators and spaces that do not break. */
const KEPT_TOGETHER = /^[+\-\u2212]?[\p{Nd}.,'\u2019\u00A0\u202F]*$/u;

const WHITE_SPACE = /\s/u;

/** After a run of low lines, but not one that ends the text. */
const AFTER_LOW_LINES = /(?<=_)(?!_)/u;

/** How long a code can be: each place where it can break takes time to lay out. */
const LONGEST_CODE = 200;

/** Whether a value is one word with a low line in it, no longer than a code, and no number. */
export function isCode({ text, form }: ShownValue): boolean {
  return (
    form !== "number" &&
    text.length <= LONGEST_CODE &&
    text.includes("_") &&
    !WHITE_SPACE.test(text)
  );
}

/** The parts between which a line can break a code. A value that is no code is one part. */
export function codeParts(value: ShownValue): readonly string[] {
  return isCode(value) ? value.text.split(AFTER_LOW_LINES) : [value.text];
}

/**
 * Whether a line could cut a number inside: it has something other than digits, their separators,
 * spaces that do not break and a sign at its start.
 */
export function canBeCutInside(text: string): boolean {
  return !KEPT_TOGETHER.test(text);
}

/**
 * Whether a text has a character that could close the isolate around it, and so change the order of
 * what is beside it.
 */
export function hasDirectionCharacters(text: string): boolean {
  return DIRECTION_CHARACTERS.test(text);
}
