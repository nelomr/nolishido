// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { type ColourPair, pairsBelow } from "./colour-contrast.ts";

const TEXT = 4.5;
const EDGE = 3;

const onEach = (colour: string, grounds: readonly string[]): ColourPair[] =>
  grounds.map((ground): ColourPair => [colour, ground]);

test("Text pairs of the work area", () => {
  const pairs = [
    ...onEach("ink", ["surface", "ground", "shell", "accent-tint"]),
    ...onEach("ink-2", ["surface", "ground", "accent-tint"]),
    ...onEach("ink-3", ["surface", "ground", "shell", "accent-tint"]),
    ...onEach("accent", ["surface", "ground", "shell", "accent-tint"]),
    ...onEach("accent-strong", ["surface", "accent-tint"]),
    ...onEach("on-accent", ["accent", "accent-strong"]),
    ...onEach("surface", ["ink"]),
  ];

  expect(pairsBelow(TEXT, pairs)).toEqual([]);
});

test("Text pairs of the sidebar", () => {
  const pairs = [
    ...onEach("sidebar-ink", ["sidebar", "sidebar-hover"]),
    ...onEach("sidebar-active-ink", ["surface"]),
  ];

  expect(pairsBelow(TEXT, pairs)).toEqual([]);
});

test("Text pairs of the verdicts", () => {
  const pairs = [
    ...["in-range", "watch", "out-of-range"].flatMap((verdict) =>
      onEach(verdict, ["surface", `${verdict}-tint`]),
    ),
    ...onEach("out-of-range", ["ground"]),
    ...onEach("ink", ["watch-tint", "out-of-range-tint"]),
  ];

  expect(pairsBelow(TEXT, pairs)).toEqual([]);
});

test("Edges and focus rings", () => {
  const pairs = [
    ...onEach("rule-strong", ["surface", "ground"]),
    ...onEach("accent", ["surface", "ground"]),
    ...onEach("out-of-range", ["surface"]),
    ...onEach("sidebar-ink", ["sidebar"]),
    ...onEach("surface", ["sidebar"]),
  ];

  expect(pairsBelow(EDGE, pairs)).toEqual([]);
});
