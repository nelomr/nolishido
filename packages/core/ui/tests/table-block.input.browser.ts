// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The order of a table, asked for by a press and by keys that the browser itself takes, and a long
// table scrolled by them. It runs only with `test:page`, which opens the Chrome that takes them.
import { expect, test } from "vite-plus/test";
import { commands, page } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import {
  AppButton,
  TableBlock,
  type TableColumn,
  type TableOrder,
  type TableRow,
} from "../src/index.ts";
import { every, inPage, usePage } from "./in-page.ts";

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

const COLUMNS: readonly TableColumn[] = [
  { id: "title", label: "Title", kind: "text", canOrder: true },
  { id: "author", label: "Author", kind: "text", canOrder: true },
  { id: "shelf", label: "Shelf", kind: "text" },
];

const row = (title: string, author: string): TableRow => ({
  id: title,
  cells: {
    title: { text: title, form: "text" },
    author: { text: author, form: "text" },
    shelf: { text: "North", form: "text" },
  },
});

/**
 * The app around the table: it has the rows and their order, keeps what it is asked for, and gives
 * other rows only when `bring` says that they have come.
 */
const appWithATable = async (order?: TableOrder) => {
  await page.viewport(900, 600);
  const rows = shallowRef([row("Globe", "Costa"), row("Atlas", "Reyes")]);
  const ordered = shallowRef(order);
  const asked: TableOrder[] = [];
  const host = await inPage(
    () => [
      h(AppButton, { label: "Borrow" }),
      h(TableBlock, {
        name: "Loans",
        columns: COLUMNS,
        rows: rows.value,
        order: ordered.value,
        texts: { empty: "No loans yet", waiting: "Not here yet" },
        onAskOrder: (wanted: TableOrder) => asked.push(wanted),
      }),
    ],
    { width: "800px" },
  );
  const bring = async (): Promise<void> => {
    ordered.value = asked.at(-1);
    rows.value = rows.value.toReversed();
    await nextTick();
  };
  const titles = (): string[] =>
    every("tbody tr > :first-child", host).map((found) => found.textContent.trim());
  return { host, asked, bring, titles };
};

const heads = (host: HTMLElement): HTMLElement[] => every("thead th", host);

const nameButtons = (host: HTMLElement): HTMLElement[] => every("thead th button", host);

/** The paths of the sign that a name of a column has. */
const signOf = (head: Element): string[] =>
  [...head.querySelectorAll("svg path")].map((path) => path.getAttribute("d") ?? "").toSorted();

test("Press on the name of a column", async () => {
  const { host, asked, titles } = await appWithATable();

  const [first] = nameButtons(host);
  if (first !== undefined) {
    await pressOn(first);
  }
  await nextTick();

  expect({
    buttons: heads(host).map((head) => head.querySelector("button")?.textContent.trim() ?? "none"),
    asked,
    rows: titles(),
  }).toEqual({
    buttons: ["Title", "Author", "none"],
    asked: [{ column: "title", direction: "ascending" }],
    rows: ["Globe", "Atlas"],
  });
});

/** The signs of Lucide: `chevron-up`, and `chevrons-up-down` for a column with no order. */
const UP = ["m18 15-6-6-6 6"];
const UP_AND_DOWN = ["m7 15 5 5 5-5", "m7 9 5-5 5 5"];

test("Order that the rows have", async () => {
  const { host, asked } = await appWithATable({ column: "title", direction: "ascending" });
  const told = heads(host).map((head) => head.getAttribute("aria-sort") ?? "none");
  const signs = heads(host).map(signOf);

  for (const button of nameButtons(host)) {
    await pressOn(button);
  }

  expect({ told, signs, asked }).toEqual({
    told: ["ascending", "none", "none"],
    signs: [UP, UP_AND_DOWN, []],
    asked: [
      { column: "title", direction: "descending" },
      { column: "author", direction: "ascending" },
    ],
  });
});

test("With the keyboard", async () => {
  const { host, asked, bring, titles } = await appWithATable();
  const focused = (): string => {
    const index = nameButtons(host).findIndex((button) => button === document.activeElement);
    return index === -1 ? "elsewhere" : `button ${index + 1}`;
  };

  // A press before the table, so that the keys go to this page.
  await pressOn(every("button", host)[0] ?? host);
  await commands.pressKey("Tab");
  const reached = [focused()];
  await commands.pressKey("Tab");
  reached.push(focused());
  await commands.pressKey("Space");
  await bring();
  reached.push(focused());
  await commands.pressKey("Enter");
  await bring();
  reached.push(focused());

  expect({ reached, asked, rows: titles() }).toEqual({
    reached: ["button 1", "button 2", "button 2", "button 2"],
    asked: [
      { column: "author", direction: "ascending" },
      { column: "author", direction: "descending" },
    ],
    rows: ["Globe", "Atlas"],
  });
});

/** The first 200 rows of 100,000, after a button. */
const appWithALongTable = async (): Promise<HTMLElement> => {
  await page.viewport(900, 700);
  const rows = Array.from({ length: 200 }, (_row, index) => row(`Book ${index + 1}`, "Costa"));
  return inPage(
    () => [
      h(AppButton, { label: "Borrow" }),
      h(TableBlock, {
        name: "Loans",
        columns: COLUMNS.map(({ id, label, kind }) => ({ id, label, kind })),
        rows,
        total: { kind: "known", count: 100_000 },
        texts: { empty: "No loans yet", waiting: "Not here yet" },
      }),
    ],
    { width: "800px" },
  );
};

/** What has the focus: its role and name, and whether a ring is drawn around it. */
const focusedPlace = () => {
  const element = document.activeElement ?? document.body;
  const { outlineStyle, outlineWidth, boxShadow } = getComputedStyle(element);
  const ringed = outlineStyle !== "none" && Number.parseFloat(outlineWidth) > 0;
  return {
    role: element.getAttribute("role"),
    name: element.getAttribute("aria-label"),
    seen: element.matches(":focus-visible") && (ringed || boxShadow !== "none"),
  };
};

test("Scrolled with the keyboard", async () => {
  const host = await appWithALongTable();

  // A press before the table, so that the keys go to this page.
  await pressOn(every("button", host)[0] ?? host);
  await commands.pressKey("Tab");
  const region = document.activeElement ?? document.body;
  const focus = focusedPlace();
  await commands.pressKey("PageDown");

  expect(focus).toEqual({ role: "region", name: "Loans", seen: true });
  await expect.poll(() => region.scrollTop).toBeGreaterThan(100);
});
