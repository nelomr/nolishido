// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { rangeToAsk, type RowsWanted } from "../src/blocks/needed-range.ts";
import type { TableRange, TableTotal } from "../src/blocks/table-columns.ts";

const rows = (first: number, count: number): TableRange => ({ first, count });
const known = (count: number): TableTotal => ({ kind: "known", count });
const UNKNOWN: TableTotal = { kind: "unknown" };
/** The first places of the pages that are not to be asked for now. */
const pages = (...firsts: readonly number[]): ReadonlySet<number> => new Set(firsts);

/** The first page of 1,000 rows is here, the scroll is going on and nothing was asked. */
const wanted = (given: Partial<RowsWanted>): TableRange | undefined =>
  rangeToAsk({
    inSight: rows(0, 14),
    here: rows(0, 100),
    total: known(1000),
    atRest: false,
    askedPages: pages(),
    ...given,
  });

test("Scroll to the next page", () => {
  expect({
    untilRow99: wanted({ inSight: rows(86, 14) }),
    atRow100: wanted({ inSight: rows(87, 14) }),
  }).toEqual({ untilRow99: undefined, atRow100: rows(100, 100) });
});

test("Far place", () => {
  const far = { inSight: rows(70_049, 14), total: known(100_000) };
  expect({
    whileItGoesOn: wanted(far),
    atRest: wanted({ ...far, atRest: true }),
    overTwoPages: wanted({ ...far, inSight: rows(70_095, 10), atRest: true }),
  }).toEqual({
    whileItGoesOn: undefined,
    atRest: rows(70_000, 100),
    overTwoPages: rows(70_000, 200),
  });
});

test("Rows that come late", () => {
  const at700 = { inSight: rows(720, 14), atRest: true };
  expect({
    after300WasAsked: wanted({ ...at700, askedPages: pages(300) }),
    onceAsked: wanted({ ...at700, askedPages: pages(300, 700) }),
    whenThoseFrom300Came: wanted({ ...at700, here: rows(300, 100), askedPages: pages(700) }),
  }).toEqual({
    after300WasAsked: rows(700, 100),
    onceAsked: undefined,
    whenThoseFrom300Came: undefined,
  });
});

test("Total that is not known", () => {
  const atTheEnd = { inSight: rows(88, 13), total: UNKNOWN };
  expect({
    first: wanted(atTheEnd),
    again: wanted({ ...atTheEnd, atRest: true, askedPages: pages(100) }),
    when140Came: wanted({
      inSight: rows(127, 13),
      here: rows(0, 140),
      total: known(140),
      atRest: true,
    }),
  }).toEqual({ first: rows(100, 100), again: undefined, when140Came: undefined });
});

test("A page that was asked is left out, though rows in sight are of it", () => {
  const overTwoPages = { inSight: rows(195, 14), atRest: true };
  expect(wanted({ ...overTwoPages, askedPages: pages(100) })).toEqual(rows(200, 100));
});

test("What is asked is the first run of whole pages that lacks and was not asked", () => {
  const overThreePages = { inSight: rows(150, 200), atRest: true };
  expect({
    endsBeforeAnAskedOne: wanted({ ...overThreePages, askedPages: pages(200) }),
    beginsAfterTheAskedOnes: wanted({ ...overThreePages, askedPages: pages(100, 200) }),
    allAsked: wanted({ ...overThreePages, askedPages: pages(100, 200, 300) }),
  }).toEqual({
    endsBeforeAnAskedOne: rows(100, 100),
    beginsAfterTheAskedOnes: rows(300, 100),
    allAsked: undefined,
  });
});

test("A page that is here, between others in sight, is not asked for", () => {
  const around = { inSight: rows(90, 161), here: rows(100, 100), atRest: true };
  expect({
    first: wanted(around),
    next: wanted({ ...around, askedPages: pages(0) }),
  }).toEqual({ first: rows(0, 100), next: rows(200, 100) });
});

test("Rows just before those that are here are asked for while the scroll goes on", () => {
  expect(wanted({ inSight: rows(295, 10), here: rows(300, 100) })).toEqual(rows(200, 100));
});

test("Last page is asked for whole", () => {
  expect({
    next: wanted({ inSight: rows(990, 14), here: rows(900, 100), total: known(1050) }),
    far: wanted({ inSight: rows(1040, 10), total: known(1050), atRest: true }),
  }).toEqual({ next: rows(1000, 100), far: rows(1000, 100) });
});

test("Total of at least what is here has rows to ask for, and a known one has none", () => {
  const atTheEnd = { inSight: rows(96, 5), atRest: true };
  expect({
    atLeast: wanted({ ...atTheEnd, total: { kind: "at-least", count: 100 } }),
    known: wanted({ ...atTheEnd, total: known(100) }),
  }).toEqual({ atLeast: rows(100, 100), known: undefined });
});
