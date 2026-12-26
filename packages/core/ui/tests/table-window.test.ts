// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import type { TableRange, TableTotal } from "../src/blocks/table-columns.ts";
import { isDrawnWhole, rowsCovered } from "../src/blocks/table-window.ts";

const here = (first: number, count: number): TableRange => ({ first, count });
const known = (count: number): TableTotal => ({ kind: "known", count });
const atLeast = (count: number): TableTotal => ({ kind: "at-least", count });
const UNKNOWN: TableTotal = { kind: "unknown" };

test("Table that is drawn whole", () => {
  expect({
    none: isDrawnWhole(here(0, 0), known(0)),
    the200: isDrawnWhole(here(0, 200), known(200)),
    the201: isDrawnWhole(here(0, 201), known(201)),
  }).toEqual({ none: true, the200: true, the201: false });
});

test("Table that lacks some of its rows is not drawn whole", () => {
  expect({
    all: isDrawnWhole(here(0, 100), known(100)),
    firstOnes: isDrawnWhole(here(0, 200), known(100_000)),
    notFromTheFirst: isDrawnWhole(here(100, 100), known(200)),
    atLeastSoMany: isDrawnWhole(here(0, 100), atLeast(100)),
    notKnown: isDrawnWhole(here(0, 100), UNKNOWN),
  }).toEqual({
    all: true,
    firstOnes: false,
    notFromTheFirst: false,
    atLeastSoMany: false,
    notKnown: false,
  });
});

test("Scroll over a known total covers it, and never less than the rows that are here", () => {
  expect({
    firstOnes: rowsCovered(here(0, 200), known(100_000)),
    inTheMiddle: rowsCovered(here(300, 100), known(1000)),
    pastTheTotal: rowsCovered(here(900, 100), known(950)),
  }).toEqual({ firstOnes: 100_000, inTheMiddle: 1000, pastTheTotal: 1000 });
});

test("Scroll over a total of at least so many covers one row more", () => {
  expect({
    moreThanHere: rowsCovered(here(0, 100), atLeast(500)),
    asManyAsHere: rowsCovered(here(0, 100), atLeast(100)),
    fewerThanHere: rowsCovered(here(200, 100), atLeast(100)),
  }).toEqual({ moreThanHere: 501, asManyAsHere: 101, fewerThanHere: 301 });
});

test("Scroll over a total that is not known covers one row after the last one here", () => {
  expect({
    none: rowsCovered(here(0, 0), UNKNOWN),
    firstOnes: rowsCovered(here(0, 100), UNKNOWN),
    fromTheSecondPage: rowsCovered(here(100, 40), UNKNOWN),
  }).toEqual({ none: 1, firstOnes: 101, fromTheSecondPage: 141 });
});
