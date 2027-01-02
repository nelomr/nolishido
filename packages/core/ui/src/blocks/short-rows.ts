// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { TextPiece } from "./text-line.ts";

const FEWEST_ROWS = 6;

const MOST_CHARACTERS = 20;

/** Of the whole row, its values included. A character of two UTF-16 units is one. */
const charactersIn = (row: readonly TextPiece[]): number =>
  Array.from(row.map(({ text }) => text).join("")).length;

/** Whether the rows of a list are many and short enough to go in two columns. */
export function hasShortRows(rows: readonly (readonly TextPiece[])[]): boolean {
  return rows.length >= FEWEST_ROWS && rows.every((row) => charactersIn(row) <= MOST_CHARACTERS);
}
