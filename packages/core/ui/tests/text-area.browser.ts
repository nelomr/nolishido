// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import { TextArea } from "../src/index.ts";
import { inPage, one, usePage } from "./in-page.ts";

usePage();

const linesTyped = (count: number): string =>
  Array.from({ length: count }, (_line, index) => `line ${index + 1}`).join("\n");

test("Text of many lines", async () => {
  const text = shallowRef("");
  await inPage(
    () =>
      h(TextArea, {
        modelValue: text.value,
        label: "Summary",
        "onUpdate:modelValue": (value: string) => {
          text.value = value;
        },
      }),
    { width: "300px" },
  );
  const field = one("textarea", HTMLTextAreaElement);
  const lineHeight = Number.parseFloat(getComputedStyle(field).lineHeight);
  const empty = field.getBoundingClientRect().height;
  /** How many lines the field is high, counting that of the empty one, to two decimals. */
  const linesHigh = async (count: number): Promise<number> => {
    await userEvent.clear(field);
    await userEvent.type(field, linesTyped(count));
    await nextTick();
    const height = field.getBoundingClientRect().height;
    return Math.round(((height - empty) / lineHeight + 1) * 100) / 100;
  };

  const three = await linesHigh(3);
  // What eight lines of text take, which is the most that the field shows of forty.
  const eight = await linesHigh(8);
  const forty = await linesHigh(40);

  expect({
    three,
    eight,
    forty,
    restInside: field.scrollHeight > field.clientHeight,
    kept: text.value,
  }).toEqual({
    three: 3,
    eight: 8,
    forty: 8,
    restInside: true,
    kept: linesTyped(40),
  });
});
