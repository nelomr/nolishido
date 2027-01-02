// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The foot of a page with the keys and the settings of the browser itself. It runs only with
// `test:page`, which opens the Chrome that takes them.
import { afterEach, expect, test } from "vite-plus/test";
import { commands, page } from "vite-plus/test/browser";
import { h } from "vue";

import { TextInput } from "../src/index.ts";
import { drawn, every, inPage, nextFrame, usePage } from "./in-page.ts";
import { footParts, footWith, longPage } from "./page-with-a-foot.ts";

usePage();
afterEach(async () => {
  await commands.preferMotion(null);
  window.scrollTo({ top: 0, behavior: "instant" });
});

/** A press in the middle of an element: the test is in a frame, and the browser counts from its window. */
const pressOn = async (element: Element): Promise<void> => {
  const frame = window.frameElement?.getBoundingClientRect() ?? new DOMRect();
  const scale = frame.width === 0 ? 1 : frame.width / window.innerWidth;
  const box = element.getBoundingClientRect();
  await commands.pressAt(
    frame.left + (box.left + box.width / 2) * scale,
    frame.top + (box.top + box.height / 2) * scale,
  );
};

test("Press to go on", async () => {
  await page.viewport(800, 600);
  const host = await longPage();
  const { more } = footParts(host);
  const pressedWith = async (motion: "reduce" | "no-preference") => {
    await commands.preferMotion(motion);
    window.scrollTo({ top: 0, behavior: "instant" });
    await drawn();
    more.click();
    await nextFrame();
    const atOnce = window.scrollY === 300;
    await expect.poll(() => window.scrollY).toBe(300);
    return { atOnce };
  };

  const lessMotion = await pressedWith("reduce");
  const motion = await pressedWith("no-preference");

  expect({ lessMotion, motion }).toEqual({
    lessMotion: { atOnce: true },
    motion: { atOnce: false },
  });
});

test("Focus under the foot", async () => {
  await page.viewport(800, 600);
  const labels = Array.from({ length: 20 }, (_, index) => `Shelf ${index + 1}`);
  const host = await inPage(() => [
    h(
      "div",
      labels.map((label) => h(TextInput, { modelValue: "", label })),
    ),
    footWith(),
  ]);
  await drawn();
  const { foot } = footParts(host);
  const fields = every("input", host);
  const first = fields[0];
  if (first !== undefined) {
    await pressOn(first);
  }

  const hidden: string[] = [];
  for (const [index, field] of fields.entries()) {
    if (index > 0) {
      await commands.pressKey("Tab");
      await drawn();
    }
    const box = field.getBoundingClientRect();
    const whole = box.top >= -0.5 && box.bottom <= foot.getBoundingClientRect().top + 0.5;
    if (document.activeElement !== field || !whole) {
      hidden.push(labels[index] ?? "");
    }
  }

  expect({ fields: fields.length, hidden }).toEqual({ fields: 20, hidden: [] });
});
