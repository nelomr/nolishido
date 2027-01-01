// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Where the focus goes by the keys of the browser itself. It runs only with `test:page`, which opens
// the Chrome that takes them.
import { expect, test } from "vite-plus/test";
import { commands } from "vite-plus/test/browser";
import { h } from "vue";

import { AppButton, TextInput } from "../src/index.ts";
import { every, inPage, nth, one, usePage } from "./in-page.ts";

usePage();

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

test("Tab goes where the browser takes it", async () => {
  const host = await inPage(() => [
    h(AppButton, { label: "Borrow" }),
    h(
      TextInput,
      { modelValue: "", label: "Name", hint: "As on the card", hintLabel: "What to write" },
      { hint: () => h("a", { href: "#shelves" }, "The shelves") },
    ),
  ]);
  expect(every("button", host)).toHaveLength(2);
  const names = new Map<Element, string>([
    [nth("button", 0), "button"],
    [nth("button", 1), "button of the hint"],
    [one("input", HTMLInputElement, host), "field"],
  ]);
  const focused = (): string => {
    const element = document.activeElement;
    return (element && names.get(element)) ?? element?.outerHTML ?? "nothing";
  };

  await pressOn(nth("button", 0));
  const reached = [focused()];
  await commands.pressKey("Tab");
  reached.push(focused());
  await commands.pressKey("Tab");
  reached.push(focused());

  expect(reached).toEqual(["button", "button of the hint", "field"]);
});
