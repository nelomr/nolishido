// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { TableRange, TableTotal } from "./table-columns.ts";

/** What a long table knows when it decides whether to ask for rows. */
export interface RowsWanted {
  /** The rows in sight. */
  readonly inSight: TableRange;
  /** The rows that the app gave. */
  readonly here: TableRange;
  readonly total: TableTotal;
  /** The scroll has stopped. */
  readonly atRest: boolean;
  /** What was asked last, if something was. */
  readonly asked: TableRange | undefined;
}

/** Rows are asked for by whole pages, so that an app can keep them by their first place. */
const PAGE = 100;

/** The first and the last places in sight that are not here, if some are not. */
const missingInSight = (
  inSight: TableRange,
  here: TableRange,
  total: TableTotal,
): { readonly first: number; readonly last: number } | undefined => {
  const hereEnd = here.first + here.count;
  const isHere = (place: number): boolean => place >= here.first && place < hereEnd;
  const known = total.kind === "known" ? total.count : Number.POSITIVE_INFINITY;
  const end = Math.min(inSight.first + inSight.count, known);
  const first = isHere(inSight.first) ? hereEnd : inSight.first;
  const last = isHere(end - 1) ? here.first - 1 : end - 1;
  return first <= last ? { first, last } : undefined;
};

/** The whole pages that hold the places from `first` to `last`. */
const pagesHolding = (first: number, last: number): TableRange => {
  const start = Math.floor(first / PAGE) * PAGE;
  return { first: start, count: (Math.floor(last / PAGE) + 1) * PAGE - start };
};

const isSame = (range: TableRange, other: TableRange | undefined): boolean =>
  range.first === other?.first && range.count === other.count;

/** Whether two ranges share a row or one follows the other. */
const touches = (range: TableRange, other: TableRange): boolean =>
  range.first <= other.first + other.count && other.first <= range.first + range.count;

/**
 * Which rows to ask the app for now: the whole pages of 100 that hold what is in sight and is not
 * here. Nothing when no row in sight is missing, when that was asked last, or while the scroll goes
 * on far from the rows that are here.
 */
export function rangeToAsk(wanted: RowsWanted): TableRange | undefined {
  const { inSight, here, total, atRest, asked } = wanted;
  const missing = missingInSight(inSight, here, total);
  if (missing === undefined) {
    return undefined;
  }
  const range = pagesHolding(missing.first, missing.last);
  const now = atRest || touches(range, here);
  return now && !isSame(range, asked) ? range : undefined;
}
