// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import {
  cellsOf,
  type TableCell,
  type TableColumn,
  type TableRange,
  type TableRow,
  type TableTotal,
} from "./table-columns.ts";

/** The most rows that a table draws all at once. */
const WHOLE_UP_TO = 200;

/** A row as it is drawn: one that is here, or the place of one that has not come. */
export interface DrawnRow {
  /** Its place, since two rows can come with one id. */
  readonly key: number;
  /** Its place among all, counted from 0, in a long table. */
  readonly place?: number | undefined;
  readonly cells: readonly TableCell[];
  /** The words that say that it has not come. */
  readonly waiting?: string | undefined;
}

/** The room that the rows which are not drawn take before and after those that are. */
export interface RowSpaces {
  readonly before: number;
  readonly after: number;
}

/** Where a row begins and ends in what scrolls. */
export interface RowExtent {
  readonly start: number;
  readonly end: number;
}

/**
 * Whether every row of a table is drawn, and not only those in sight: true for up to 200 rows that are
 * all here. `here` is the rows that the app gave, by the place of the first and how many.
 */
export function isDrawnWhole(here: TableRange, total: TableTotal): boolean {
  const all = total.kind === "known" && here.first === 0 && here.count >= total.count;
  return all && here.count <= WHOLE_UP_TO;
}

/**
 * How many rows the scroll of a long table covers, counted from the first of all: those that are here
 * and those that have a place and have not come, by what is known of the total.
 */
export function rowsCovered(here: TableRange, total: TableTotal): number {
  const end = here.first + here.count;
  if (total.kind === "unknown") {
    return end + 1;
  }
  const covered = Math.max(total.count, end);
  // One row more, which waits and asks for the next ones when it comes into sight.
  return total.kind === "at-least" ? covered + 1 : covered;
}

/**
 * What a long table says of how many rows it has, its head counted: those that its scroll covers, or
 * -1 when the total is not known.
 */
export function rowsSaid(total: TableTotal, covered: number): number {
  return total.kind === "known" ? covered + 1 : -1;
}

/** The rows at some places: those that are here, and a waiting one where there is none. */
export function rowsAt(
  places: readonly number[],
  here: {
    readonly first: number;
    readonly rows: readonly { readonly original: TableRow }[];
  },
  columns: readonly TableColumn[],
  waiting: string,
): DrawnRow[] {
  return places.map((place) => {
    const row = here.rows[place - here.first];
    return row
      ? { key: place, place, cells: cellsOf(row.original, columns) }
      : { key: place, place, cells: cellsOf({ id: "", cells: {} }, columns), waiting };
  });
}

/**
 * The room around the rows that are drawn, so that the whole is as high as if all of them were.
 * `head` is the height over the first row in what scrolls, and `height` that of all the rows.
 */
export function spacesAround(drawn: readonly RowExtent[], height: number, head: number): RowSpaces {
  const first = drawn[0];
  const last = drawn.at(-1);
  if (first === undefined || last === undefined) {
    return { before: 0, after: height };
  }
  return { before: first.start - head, after: height - (last.end - head) };
}
