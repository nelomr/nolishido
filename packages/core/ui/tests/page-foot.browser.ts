// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What closes a page, as a browser keeps it at the foot of its window.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, ref } from "vue";

import NamedValue from "../src/atoms/named-value.vue";
import { FieldRow, TextInput } from "../src/index.ts";
import {
  appStyleFirst,
  boxesAfter,
  drawn,
  every,
  isInWindow,
  one,
  passes,
  stateOf,
  usePage,
} from "./in-page.ts";
import { footParts, isSeen, longPage, pageWithAFoot, scrollToEnd } from "./page-with-a-foot.ts";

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

test("Focus in the foot", async () => {
  await page.viewport(800, 600);
  const host = await longPage();
  const { action, more } = footParts(host);
  /** Where the page is once a button has the focus. */
  const focused = async (button: HTMLElement) => {
    button.focus();
    await drawn();
    return { onIt: document.activeElement === button, scrolled: Math.round(window.scrollY) };
  };

  const onTheAction = await focused(action);
  const onMore = await focused(more);

  expect({ onTheAction, onMore }).toEqual({
    onTheAction: { onIt: true, scrolled: 0 },
    onMore: { onIt: true, scrolled: 0 },
  });
});

test("End of the page with the focus in the button that goes on", async () => {
  await page.viewport(800, 600);
  // With a link at the start, a Tab that has lost its place does not land in the foot.
  const host = await pageWithAFoot(() => [
    h("a", { href: "#shelves" }, "The shelves"),
    h("div", { style: { height: "1200px" } }),
  ]);
  const { foot, action, more } = footParts(host);
  let done = 0;
  action.addEventListener("click", () => {
    done += 1;
  });
  const { clientHeight, scrollHeight } = document.documentElement;
  /** Enter, and the wait until the page has gone on by half a window, or to its end. */
  const pressed = async (): Promise<void> => {
    const next = Math.min(
      Math.round(window.scrollY) + clientHeight / 2,
      scrollHeight - clientHeight,
    );
    await userEvent.keyboard("{Enter}");
    await expect.poll(() => Math.round(window.scrollY)).toBe(next);
    await drawn();
  };

  more.focus();
  await drawn();
  for (let presses = 0; presses < 4 && isSeen(more); presses += 1) {
    await pressed();
  }
  const atTheEnd = {
    more: isSeen(more),
    inTheFoot: foot.contains(document.activeElement),
    onAButton: document.activeElement === action || document.activeElement === more,
  };
  const scrolled = window.scrollY;
  await userEvent.keyboard("{Enter}");
  await drawn();
  const oneMore = { done, moved: window.scrollY - scrolled };
  await userEvent.tab();

  expect({ atTheEnd, oneMore, tabbedToTheAction: document.activeElement === action }).toEqual({
    atTheEnd: { more: false, inTheFoot: true, onAButton: false },
    oneMore: { done: 0, moved: 0 },
    tabbedToTheAction: true,
  });
});

test("Foot higher than the room that is kept", async () => {
  await page.viewport(800, 600);
  appStyleFirst(":root { --page-foot-room: 12rem; }");
  const labels = Array.from({ length: 20 }, (_, index) => `Shelf ${index + 1}`);
  const host = await pageWithAFoot(
    () => [
      h(
        "div",
        labels.map((label) => h(TextInput, { modelValue: "", label })),
      ),
    ],
    () => [h("p", { style: { height: "118px", margin: "0" } }, "Opening hours")],
  );
  const { foot } = footParts(host);
  const fields = every("input", host);

  const hidden: string[] = [];
  for (const [index, field] of fields.entries()) {
    field.focus();
    await drawn();
    const box = field.getBoundingClientRect();
    const whole = box.top >= -0.5 && box.bottom <= foot.getBoundingClientRect().top + 0.5;
    if (document.activeElement !== field || !whole) {
      hidden.push(labels[index] ?? "");
    }
  }

  expect({
    footHeight: Math.round(foot.getBoundingClientRect().height),
    fields: fields.length,
    hidden,
  }).toEqual({ footHeight: 175, fields: 20, hidden: [] });
});

test("Name whose row goes under the foot", async () => {
  await page.viewport(800, 600);
  /** 75 characters with one dot and no space. */
  const value = `${"a1".repeat(20)}.${"b2".repeat(17)}`;
  const words = { copyLabel: "Copy", copiedLabel: "Copied", label: "Atlas, show its whole value" };
  const atlas = () => h(NamedValue, { name: "Atlas", value, ...words });
  const above = ref(0);
  const host = await pageWithAFoot(() => [
    h("div", { style: { height: `${above.value}px` } }),
    h("dl", h(FieldRow, { label: "Shelf" }, { default: atlas })),
    h("div", { style: { height: "700px" } }),
  ]);
  const foot = one("[data-page-foot]", HTMLElement, host);
  const row = one(".field-row", HTMLElement, host);
  const button = one("button[aria-expanded]", HTMLButtonElement, row);
  const box = one(`#${CSS.escape(button.getAttribute("aria-controls") ?? "")}`, HTMLElement, host);
  above.value = foot.getBoundingClientRect().top + 8 - row.getBoundingClientRect().height;
  await drawn();
  const underTheFoot = Math.round(
    row.getBoundingClientRect().bottom - foot.getBoundingClientRect().top,
  );
  /** Where the page is, and where what the name opened is seen. */
  const now = () => {
    const [seen, held, closing] = [box, row, foot].map((part) => part.getBoundingClientRect());
    return {
      scrolled: Math.round(window.scrollY),
      state: stateOf(button, box),
      whole: isInWindow(box) && box.scrollHeight <= box.clientHeight,
      overItsRow: (seen?.bottom ?? 0) <= (held?.top ?? 0) + 0.5,
      overTheFoot: (seen?.bottom ?? 0) <= (closing?.top ?? 0) + 0.5,
    };
  };

  await userEvent.click(button);
  await passes(0);
  await drawn();
  const pressed = now();
  await userEvent.tab();
  await passes(0);
  await drawn();
  const tabbed = now();
  const copy = one("button", HTMLButtonElement, box);

  const still = { scrolled: 0, state: "open", whole: true, overItsRow: true, overTheFoot: true };
  expect({ underTheFoot, pressed, tabbed, onCopy: document.activeElement === copy }).toEqual({
    underTheFoot: 8,
    pressed: still,
    tabbed: still,
    onCopy: true,
  });
});
