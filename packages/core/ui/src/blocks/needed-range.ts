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
  /** The first places of the pages that are not to be asked for now. */
  readonly askedPages: ReadonlySet<number>;
}

/** Rows are asked for by whole pages, so that an app can keep them by their first place. */
const PAGE = 100;

/** The first places of the pages of a range of whole pages. */
export function pagesOf({ first, count }: TableRange): readonly number[] {
  return Array.from({ length: count / PAGE }, (_page, index) => first + index * PAGE);
}

/** The place after the last one of the page that begins at `page` that has a row. */
const endOfPage = (page: number, total: TableTotal): number =>
  Math.min(page + PAGE, total.kind === "known" ? total.count : Number.POSITIVE_INFINITY);

const holds = (here: TableRange, first: number, end: number): boolean =>
  here.first <= first && end <= here.first + here.count;

/** Whether every row of the page that begins at `page` is here. */
export function isWholePageHere(page: number, here: TableRange, total: TableTotal): boolean {
  return holds(here, page, endOfPage(page, total));
}

/** Whether a row in sight of the page that begins at `page` is not here. */
const lacksInSight = (page: number, { inSight, here, total }: RowsWanted): boolean => {
  const first = Math.max(page, inSight.first);
  const end = Math.min(endOfPage(page, total), inSight.first + inSight.count);
  return first < end && !holds(here, first, end);
};

/** The runs of whole pages that lack a row in sight and were not asked, in order. */
const runsNotAsked = (wanted: RowsWanted): readonly TableRange[] => {
  const { inSight, askedPages } = wanted;
  const runs: { first: number; count: number }[] = [];
  const end = inSight.first + inSight.count;
  for (let page = Math.floor(inSight.first / PAGE) * PAGE; page < end; page += PAGE) {
    if (askedPages.has(page) || !lacksInSight(page, wanted)) {
      continue;
    }
    const run = runs.at(-1);
    if (run !== undefined && run.first + run.count === page) {
      run.count += PAGE;
    } else {
      runs.push({ first: page, count: PAGE });
    }
  }
  return runs;
};

/** Whether two ranges share a row or one follows the other. */
const touches = (range: TableRange, other: TableRange): boolean =>
  range.first <= other.first + other.count && other.first <= range.first + range.count;

/**
 * Which rows to ask the app for now: each run of whole pages of 100 that lacks a row in sight and
 * was not asked. While the scroll goes on, only the runs next to the rows that are here.
 */
export function rangesToAsk(wanted: RowsWanted): readonly TableRange[] {
  return runsNotAsked(wanted).filter((range) => wanted.atRest || touches(range, wanted.here));
}

/** The first of those ranges, if there is one. */
export function rangeToAsk(wanted: RowsWanted): TableRange | undefined {
  return rangesToAsk(wanted)[0];
}
