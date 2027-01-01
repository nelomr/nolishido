// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The fields of a block, as a browser lays them out.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h } from "vue";

import { FieldsBlock } from "../src/index.ts";
import { inPage, scrollsSideways, usePage } from "./in-page.ts";

usePage();

/** The range of the element that holds this text and nothing else, if there is one. */
const rangeOf = (host: HTMLElement, text: string): Range | undefined => {
  const holder = [...host.querySelectorAll("*")].findLast(
    (element) => element.textContent === text,
  );
  if (holder === undefined) {
    return undefined;
  }
  const range = document.createRange();
  range.selectNodeContents(holder);
  return range;
};

test("Narrow place", async () => {
  const name = "Books that this reader still has out";
  const code = "9f2c4e8a1b7d3f60a5c8e2d4b6f901837a2c4e6b8d0f1a3c5e7b9d2f4a6c8e01";
  await page.viewport(320, 600);
  const fields = [{ id: "mark", label: name, value: { text: code, form: "text" as const } }];
  const host = await inPage(() => h(FieldsBlock, { fields }), { width: "320px" });

  const named = rangeOf(host, name)?.getBoundingClientRect();
  const value = rangeOf(host, code);
  const lines = new Set([...(value?.getClientRects() ?? [])].map(({ top }) => Math.round(top)));

  expect({
    under: (value?.getBoundingClientRect().top ?? -1) >= (named?.bottom ?? 0),
    broken: lines.size > 1,
    inside: (value?.getBoundingClientRect().right ?? Number.NaN) <= 320.5,
    sideways: scrollsSideways(),
  }).toEqual({ under: true, broken: true, inside: true, sideways: false });
});

/** The digits of a number that cannot be seen in a window: outside of it, or under something. */
const digitsOutOfSight = (host: HTMLElement, digits: string): string[] => {
  const node = rangeOf(host, digits)?.startContainer.firstChild;
  if (node === undefined || node === null) {
    return ["the number is not there"];
  }
  return Array.from({ length: digits.length }, (_digit, at) => digits.charAt(at)).filter(
    (_, at) => {
      const range = document.createRange();
      range.setStart(node, at);
      range.setEnd(node, at + 1);
      // Where the line wraps, an engine also gives an empty box, at the end of the line before.
      const box = [...range.getClientRects()].find((each) => each.width > 0);
      if (box === undefined) {
        return true;
      }
      const onTop = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      return (
        box.left < -0.5 ||
        box.right > window.innerWidth + 0.5 ||
        node.parentElement?.contains(onTop) !== true
      );
    },
  );
};

test("Number longer than its line", async () => {
  const digits = "115792089237316195423570985008687907853269984665640564039457584007913129639935";
  await page.viewport(320, 600);
  const fields = [
    { id: "supply", label: "Supply", value: { text: digits, form: "number" as const } },
  ];
  const host = await inPage(() => h(FieldsBlock, { fields }), { width: "320px" });

  expect({ sideways: scrollsSideways(), unseen: digitsOutOfSight(host, digits) }).toEqual({
    sideways: false,
    unseen: [],
  });
});
