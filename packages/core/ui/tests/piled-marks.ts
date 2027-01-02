// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Marks piled on the letters of a text go out of its line, and no page says how far. So they count as
// drawn up to where they are cut.

/** Under a letter and over it. */
export const MARKS = "\u0347\u0305";

/** The same, with 50 marks on each letter and digit: half of them under it and half over it. */
export const piled = (text: string): string =>
  text.replaceAll(/[\p{L}\p{Nd}]/gu, `$&${MARKS.repeat(25)}`);

export const withoutMarks = (text: string): string => text.replaceAll(/[\u0347\u0305]/g, "");

/** The nearest box that cuts what goes out over it and under it. A box in a line is never cut. */
export const cutBoxOf = (element: Element | null): Element | null => {
  if (element === null) {
    return null;
  }
  const { display, overflowY } = getComputedStyle(element);
  return overflowY !== "visible" && display !== "inline" && display !== "contents"
    ? element
    : cutBoxOf(element.parentElement);
};
