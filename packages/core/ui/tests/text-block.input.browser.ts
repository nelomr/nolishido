// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A list of a block of text in a system that shows its own colours only, which the browser emulates.
import { afterEach, expect, test } from "vite-plus/test";
import { commands, page } from "vite-plus/test/browser";
import { h } from "vue";

import { TextBlock } from "../src/index.ts";
import { every, inPage, usePage } from "./in-page.ts";

usePage();

afterEach(async () => {
  await commands.forceColours(false);
});

const ROWS = ["Dune: 12 copies", "Ulysses: 1 copy", "Atlas of the coast: 3 copies"];

test("Forced colours", async () => {
  await page.viewport(800, 600);
  await commands.forceColours(true);
  await expect.poll(() => window.matchMedia("(forced-colors: active)").matches).toBe(true);
  const lines = ROWS.map((text) => ({
    kind: "item" as const,
    pieces: [{ kind: "words" as const, text }],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "480px" });

  const marks = every("li", host).map((row) => {
    const mark = getComputedStyle(row, "::before");
    return {
      drawn: mark.content !== "none" && Number.parseFloat(mark.width) > 0,
      inTheColourOfTheText: mark.backgroundColor === getComputedStyle(row).color,
    };
  });

  expect(marks).toEqual(ROWS.map(() => ({ drawn: true, inTheColourOfTheText: true })));
});
