// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { pressed, type SelectState, type SelectStep } from "../src/molecules/select-keys.ts";

const openAt = (active: number): SelectState => ({ open: true, active, typed: "", typedAt: 0 });

/**
 * What each key does, pressed one after another from a list that is open at an option, with the
 * first one chosen. Each key comes with its time in ms.
 */
const pressing = (
  labels: readonly string[],
  from: number,
  keys: readonly (readonly [key: string, at: number])[],
) => {
  const list = { options: labels.map((label) => ({ label })), chosen: 0 };
  let state = openAt(from);
  return keys.map(([key, at]) => {
    const step: SelectStep = pressed(
      state,
      {
        key,
        altKey: false,
        ctrlKey: false,
        metaKey: false,
        repeat: false,
        isComposing: false,
        at,
      },
      list,
    );
    state = step.state;
    return { pointsAt: labels[step.state.active], open: step.state.open, choose: step.choose };
  });
};

/** A text typed with no pause: a key every 100 ms. */
const typed = (text: string): (readonly [string, number])[] =>
  Array.from(text, (key, index) => [key, 1000 + index * 100] as const);

test("Ends of the list", () => {
  const shelves = Array.from({ length: 30 }, (_, index) => `Shelf ${index + 1}`);

  const steps = pressing(shelves, 2, [
    ["PageUp", 1000],
    ["End", 2000],
    ["ArrowDown", 3000],
  ]);

  expect([steps[0]?.pointsAt, steps[2]?.pointsAt]).toEqual(["Shelf 1", "Shelf 30"]);
});

test("Text that grows", () => {
  const steps = pressing(["Lab", "Library", "Library of maps"], 0, typed("lib"));

  expect(steps.map(({ pointsAt }) => pointsAt)).toEqual(["Library", "Library", "Library"]);
});

test("Space inside a text", () => {
  const steps = pressing(["New", "New York"], 0, typed("new y"));

  expect({
    pointsAt: steps.at(-1)?.pointsAt,
    open: steps.map(({ open }) => open),
    chosen: steps.flatMap(({ choose }) => choose ?? []),
  }).toEqual({ pointsAt: "New York", open: [true, true, true, true, true], chosen: [] });
});

test("Name with an accent", () => {
  const steps = pressing(["Atlas", "Émile"], 0, typed("e"));

  expect(steps.map(({ pointsAt }) => pointsAt)).toEqual(["Émile"]);
});

test("Letter with a vowel sign", () => {
  const steps = pressing(["Atlas", "कमल", "कला", "किताब"], 0, typed("कि"));

  expect(steps.at(-1)?.pointsAt).toBe("किताब");
});
