// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What closes a page, as a browser keeps it at the foot of its window.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { ref } from "vue";

import { boxesAfter, drawn, isInWindow, usePage } from "./in-page.ts";
import { footParts, isSeen, longPage, scrollToEnd } from "./page-with-a-foot.ts";

usePage();

test("Page longer than its window", async () => {
  await page.viewport(800, 600);
  const host = await longPage();
  const { foot, action, more } = footParts(host);
  /** How far the end of the foot is from that of the window. */
  const fromTheBottom = (): number =>
    Math.round(document.documentElement.clientHeight - foot.getBoundingClientRect().bottom);
  const now = () => ({ fromTheBottom: fromTheBottom(), more: isSeen(more) });
  const atTheStart = now();

  const moved = await boxesAfter([foot, action, more], scrollToEnd);

  expect({
    longer: document.documentElement.scrollHeight >= 1200,
    atTheStart,
    atTheEnd: now(),
    moved,
  }).toEqual({
    longer: true,
    atTheStart: { fromTheBottom: 0, more: true },
    atTheEnd: { fromTheBottom: 0, more: false },
    moved: [],
  });
});

test("Very low window", async () => {
  await page.viewport(800, 470);
  const host = await longPage();
  const { foot, action } = footParts(host);
  const rest = foot.previousElementSibling;

  expect({
    afterTheRest:
      foot.getBoundingClientRect().top >= (rest?.getBoundingClientRect().bottom ?? 0) - 0.5,
    inSight: isInWindow(action),
  }).toEqual({ afterTheRest: true, inSight: false });
});

test("Page that grows", async () => {
  await page.viewport(800, 600);
  const height = ref(300);
  const host = await longPage(height);
  const { more } = footParts(host);
  const fitting = isSeen(more);

  height.value = 1200;
  await drawn();

  expect({ fitting, grown: isSeen(more) }).toEqual({ fitting: false, grown: true });
});
