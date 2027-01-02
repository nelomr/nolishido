// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A table, as a browser lays it out.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import { TableBlock, type TableColumn, type TableRow } from "../src/index.ts";
import { EACH_ISOLATE_CUT } from "./each-isolate-cut.ts";
import {
  appStyleFirst,
  every,
  inPage,
  isInside,
  one,
  scrollsSideways,
  usePage,
  wordsOf,
} from "./in-page.ts";
import { loadPackageFonts } from "./package-fonts.ts";
import { cutBoxOf, piled, withoutMarks } from "./piled-marks.ts";
import { linesWritten, rightSidesOf } from "./written-lines.ts";

usePage();

const WORDS = { empty: "No loans yet", waiting: "Not here yet" };

const text = (value: string) => ({ text: value, form: "text" as const });

/** Until the browser has laid out, and what measured it then has been drawn. */
const laidOut = (): Promise<number> =>
  new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));

/** A table with so many columns of words, and three rows, in a place of a width. */
const tableOf = async (count: number, width: string): Promise<HTMLElement> => {
  const names = ["Title", "Author", "Shelf", "Branch", "Reader", "Return"].slice(0, count);
  const columns: TableColumn[] = names.map((label) => ({ id: label, label, kind: "text" }));
  const rows: TableRow[] = ["one", "two", "three"].map((id) => ({
    id,
    cells: Object.fromEntries(names.map((name) => [name, text("Old town")])),
  }));
  return inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), { width });
};

/** Where the words of an element end: of its texts, and not of a box around them. */
const endOfWords = (element: Element): number => {
  const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  const ends: number[] = [];
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if ((node.textContent ?? "").trim() !== "") {
      const range = document.createRange();
      range.selectNodeContents(node);
      ends.push(range.getBoundingClientRect().right);
    }
  }
  return Math.round(Math.max(...ends));
};

test("Column of numbers", async () => {
  await page.viewport(800, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text" },
    { id: "copies", label: "Copies on loan", kind: "number" },
  ];
  const rows: TableRow[] = [
    ["12", "number"] as const,
    ["0.50", "number"] as const,
    ["not available", "missing"] as const,
  ].map(([value, form]) => ({
    id: value,
    cells: { title: text("Atlas"), copies: { text: value, form } },
  }));
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "600px",
  });

  const ends = [
    ...every("thead th:nth-child(2)", host),
    ...every("tbody tr > :nth-child(2)", host),
  ].map(endOfWords);

  expect({ cells: ends.length, sides: new Set(ends).size }).toEqual({ cells: 4, sides: 1 });
});

/** What inside a place is wider than its own box and can be scrolled along. */
const scrolledAlong = (host: HTMLElement): HTMLElement[] =>
  every("*", host).filter(
    (element) =>
      element.scrollWidth > element.clientWidth + 1 &&
      ["auto", "scroll"].includes(getComputedStyle(element).overflowX),
  );

/** The name that an element is read with: a box with no role has none. */
const regionName = (element: HTMLElement): string => {
  if (element.getAttribute("role") === null && element.tagName !== "SECTION") {
    return "";
  }
  const ids = element.getAttribute("aria-labelledby");
  return ids === null
    ? (element.getAttribute("aria-label") ?? "")
    : ids
        .split(/\s+/)
        .map((id) => document.getElementById(id)?.textContent?.trim() ?? "")
        .join(" ");
};

const inTabOrder = (host: HTMLElement): number =>
  every("a[href], button, input, [tabindex]", host).filter((element) => element.tabIndex >= 0)
    .length;

test("Table wider than its place", async () => {
  await page.viewport(390, 600);
  const narrow = await tableOf(6, "390px");
  await laidOut();
  const regions = scrolledAlong(narrow).map((region) => {
    region.focus();
    return {
      takesFocus: region.tabIndex === 0 && document.activeElement === region,
      name: regionName(region),
    };
  });
  const sideways = scrollsSideways();
  narrow.remove();

  await page.viewport(1000, 600);
  const wide = await tableOf(2, "900px");
  await laidOut();

  expect({
    regions,
    pageSideways: sideways,
    wide: {
      tables: every("table", wide).length,
      scrolled: scrolledAlong(wide).length,
      stops: inTabOrder(wide),
    },
  }).toEqual({
    regions: [{ takesFocus: true, name: "Loans" }],
    pageSideways: false,
    wide: { tables: 1, scrolled: 0, stops: 0 },
  });
});

test("Table that is drawn whole", async () => {
  await page.viewport(800, 600);
  const columns: TableColumn[] = [{ id: "title", label: "Title", kind: "text" }];
  const rows: TableRow[] = Array.from({ length: 200 }, (_row, index) => ({
    id: `row-${index}`,
    cells: { title: text(`Book ${index + 1}`) },
  }));
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "600px",
  });

  const drawn = every("tbody tr", host);
  const box = host.getBoundingClientRect();
  const needed =
    (drawn.at(-1)?.getBoundingClientRect().bottom ?? Number.NaN) -
    (drawn.at(0)?.getBoundingClientRect().top ?? Number.NaN);
  const scrolled = every("*", host).filter(
    (element) =>
      element.scrollHeight > element.clientHeight + 1 &&
      ["auto", "scroll", "hidden"].includes(getComputedStyle(element).overflowY),
  );

  expect({
    rows: drawn.length,
    asHighAsTheyNeed: box.height >= needed && needed > 200 * 20,
    scrolled: scrolled.length,
  }).toEqual({ rows: 200, asHighAsTheyNeed: true, scrolled: 0 });
});

/** A row of one column, whose id can be that of another. */
const book = (id: string, title: string): TableRow => ({ id, cells: { title: text(title) } });

test("Two rows with one id, then no rows", async () => {
  const [atlas, maps, globe] = [book("a", "Atlas"), book("a", "Maps"), book("g", "Globe")];
  const rows = shallowRef<readonly TableRow[]>([atlas, maps, globe]);
  const columns: TableColumn[] = [{ id: "title", label: "Title", kind: "text" }];
  const host = await inPage(() =>
    h(TableBlock, { name: "Loans", columns, rows: rows.value, texts: WORDS }),
  );
  const drawn = (): string[] => every("tbody tr", host).map((row) => row.textContent.trim());

  rows.value = [globe, atlas, maps];
  await nextTick();
  const moved = drawn();
  rows.value = [];
  await nextTick();

  expect({ moved, left: drawn() }).toEqual({
    moved: ["Globe", "Atlas", "Maps"],
    left: ["No loans yet"],
  });
});

test("Two columns with one id", async () => {
  const title: TableColumn = { id: "title", label: "Title", kind: "text" };
  const again: TableColumn = { id: "title", label: "Again", kind: "text" };
  const shelf: TableColumn = { id: "shelf", label: "Shelf", kind: "text" };
  const columns = shallowRef<readonly TableColumn[]>([title, again, shelf]);
  const rows: TableRow[] = ["one", "two"].map((id) => ({
    id,
    cells: { title: text("Atlas"), shelf: text("Old town") },
  }));
  const host = await inPage(() =>
    h(TableBlock, { name: "Loans", columns: columns.value, rows, texts: WORDS }),
  );
  /** How many cells the row of names and each row under it have. */
  const cells = (): number[] => every("tr", host).map((row) => row.children.length);
  const given = async (next: readonly TableColumn[]): Promise<number[]> => {
    columns.value = next;
    await nextTick();
    return cells();
  };

  expect([cells(), await given([shelf, again, title]), await given([title])]).toEqual([
    [3, 3, 3],
    [3, 3, 3],
    [1, 1, 1],
  ]);
});

test("Code that does not fit in a line", async () => {
  const code = "RETURN_TO_ANOTHER_BRANCH_PENDING";
  await page.viewport(320, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text" },
    { id: "state", label: "State", kind: "text" },
  ];
  const rows: TableRow[] = [
    { id: "one", cells: { title: text("Atlas of the coast"), state: text(code) } },
  ];
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "300px",
  });
  await laidOut();
  const held = every("tbody td bdi", host)[0] ?? host;
  const written = linesWritten(held);

  expect({
    severalLines: written.length > 1,
    endingOtherwise: written.slice(0, -1).filter((line) => !line.endsWith("_")),
    reads: every("tbody td", host)[0]?.innerText.trim(),
    holds: held.textContent,
    sideways: scrollsSideways(),
  }).toEqual({
    severalLines: true,
    endingOtherwise: [],
    reads: code,
    holds: code,
    sideways: false,
  });
});

test("Number with low lines in a cell", async () => {
  const given = "1_200_books_on_loan";
  await page.viewport(320, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text" },
    { id: "copies", label: "Copies", kind: "number" },
  ];
  const rows: TableRow[] = [
    {
      id: "one",
      cells: { title: text("Atlas of the coast"), copies: { text: given, form: "number" } },
    },
  ];
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "160px",
  });
  await laidOut();

  expect({
    lines: linesWritten(one("tbody td", HTMLTableCellElement, host)),
    scrolledInside: scrolledAlong(host).length,
    pageSideways: scrollsSideways(),
  }).toEqual({ lines: [given], scrolledInside: 1, pageSideways: false });
});

test("Code of several lines in a cell, from right to left", async () => {
  await loadPackageFonts();
  await page.viewport(320, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "العنوان", kind: "text" },
    { id: "state", label: "الحالة", kind: "text" },
  ];
  const code = text("RETURN_TO_ANOTHER_BRANCH_PENDING");
  const rows: TableRow[] = [{ id: "one", cells: { title: text("أطلس الساحل"), state: code } }];
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "300px",
    direction: "rtl",
  });
  const side = wordsOf(one("thead th:nth-child(2) bdi", HTMLElement, host)).right;
  const sides = rightSidesOf(one("tbody td bdi", HTMLElement, host));

  expect({
    severalLines: sides.length > 1,
    awayFromTheSide: sides.map((right) => Math.round(side - right)).filter((away) => away !== 0),
  }).toEqual({ severalLines: true, awayFromTheSide: [] });
});

test("Number wider than its fixed column, from right to left", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "العنوان", kind: "text" },
    { id: "copies", label: "نسخ", kind: "number" },
    { id: "branch", label: "الفرع", kind: "text" },
  ];
  const lent = (id: number, copies: string): TableRow => ({
    id: `row-${id}`,
    cells: {
      title: text("أطلس الساحل"),
      copies: { text: copies, form: "number" },
      branch: text("الميناء"),
    },
  });
  // A table this long keeps the widths that its columns had with the first rows that it drew.
  const given = Array.from({ length: 300 }, (_row, index) => lent(index, "3 books"));
  const rows = shallowRef<readonly TableRow[]>(given);
  const host = await inPage(
    () => h(TableBlock, { name: "Loans", columns, rows: rows.value, texts: WORDS }),
    { width: "320px", direction: "rtl" },
  );
  await expect
    .poll(() => getComputedStyle(one("table", HTMLTableElement, host)).tableLayout)
    .toBe("fixed");

  rows.value = [lent(0, "1,234,567,890 books on loan"), ...given.slice(1)];
  await nextTick();
  await laidOut();
  const cell = one("tbody td", HTMLTableCellElement, host);
  const [place, number] = [cell.getBoundingClientRect(), wordsOf(one("bdi", HTMLElement, cell))];

  expect({
    wider: number.width > place.width,
    overTheColumnBefore: Math.round(Math.max(0, number.right - place.right)),
    outAtTheEnd: number.left < place.left - 0.5,
  }).toEqual({ wider: true, overTheColumnBefore: 0, outAtTheEnd: true });
});

test("Marks piled on a code and on a number in cells", async () => {
  appStyleFirst(EACH_ISOLATE_CUT);
  await page.viewport(800, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text" },
    { id: "state", label: "State", kind: "text" },
    { id: "shelf", label: "Shelf", kind: "text" },
    { id: "copies", label: "Copies", kind: "number" },
    { id: "kept", label: "Kept", kind: "number" },
  ];
  // The marks count as characters of a code, so the first one has too many to be one. The second one
  // is a code with all of its marks.
  const [state, shelf, copies, kept] = ["RETURN_TO_BRANCH", "A_3", "12 books", "3_BOOKS"];
  const rows: TableRow[] = ["one", "two", "three"].map((id) => {
    const shown = id === "two" ? piled : (plain: string) => plain;
    return {
      id,
      cells: {
        title: text("Atlas"),
        state: text(shown(state)),
        shelf: text(shown(shelf)),
        copies: { text: shown(copies), form: "number" },
        kept: { text: shown(kept), form: "number" },
      },
    };
  });
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "700px",
  });
  const row = every("tbody tr", host)[1] ?? host;

  const cut = every("td bdi", row).map((value) => {
    const box = cutBoxOf(value) ?? document.documentElement;
    return {
      holds: withoutMarks(box.textContent),
      insideItsRow: isInside(box.getBoundingClientRect(), row.getBoundingClientRect()),
    };
  });

  expect(cut).toEqual(
    [state, shelf, copies, kept].map((value) => ({ holds: value, insideItsRow: true })),
  );
});

/** What cuts what goes out of it around an element, as what scrolls does. */
const cutAround = (element: Element): Element => {
  const parent = element.parentElement ?? document.documentElement;
  return getComputedStyle(parent).overflowX === "visible" ? cutAround(parent) : parent;
};

/** Whether the ring of the focus of a button is inside what would cut it. */
const ringIsWhole = (button: Element): boolean => {
  // A window that is not in use shows no ring in WebKit, so its room is taken from its tokens.
  const style = getComputedStyle(button);
  const room =
    Number.parseFloat(style.getPropertyValue("--focus-ring-width")) +
    Number.parseFloat(style.getPropertyValue("--focus-ring-offset"));
  const { x, y, width, height } = button.getBoundingClientRect();
  const ring = new DOMRect(x - room, y - room, width + 2 * room, height + 2 * room);
  return isInside(ring, cutAround(button).getBoundingClientRect());
};

/** Where the words of the first column of a table and the lines of the table begin. */
const beginningsOf = (table: HTMLElement): [string, number][] => {
  const name = one("thead th", HTMLTableCellElement, table);
  const first = one("tbody tr > :first-child", HTMLTableCellElement, table);
  const of = table.getAttribute("aria-label") ?? "";
  return [
    [`words of the name of ${of}`, wordsOf(one("bdi", HTMLElement, name)).left],
    [`line under the name of ${of}`, name.getBoundingClientRect().left],
    [`first words under the names of ${of}`, wordsOf(first).left],
    [`line under those words of ${of}`, first.getBoundingClientRect().left],
  ];
};

test("Text over a table", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text", canOrder: true },
    { id: "author", label: "Author", kind: "text", canOrder: true },
  ];
  const lent: TableRow[] = [{ id: "one", cells: { title: text("Atlas"), author: text("Reyes") } }];
  const host = await inPage(
    () => [
      h("p", "Loans of this month"),
      h(TableBlock, { name: "Loans", columns, rows: lent, texts: WORDS }),
      h(TableBlock, { name: "Returns", columns, rows: [], texts: WORDS }),
    ],
    { width: "600px", "margin-left": "48px" },
  );
  const side = wordsOf(one("p", HTMLParagraphElement, host)).left;

  const beginnings = every("table", host).flatMap(beginningsOf);
  const rings = every("thead th:first-child button", host).map((button) => {
    button.focus();
    return { focused: document.activeElement === button, whole: ringIsWhole(button) };
  });

  const ring = { focused: true, whole: true };
  expect({
    measured: beginnings.length,
    elsewhere: beginnings
      .filter(([, left]) => Math.abs(left - side) > 0.5)
      .map(([what, left]) => `${what}: ${Math.round((left - side) * 10) / 10} px`),
    rings,
  }).toEqual({ measured: 8, elsewhere: [], rings: [ring, ring] });
});

test("End of the last column", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  // The words of a column of numbers end where their column ends, and so does the button of its name.
  const columns: TableColumn[] = [
    { id: "title", label: "Title", kind: "text" },
    { id: "copies", label: "Copies", kind: "number", canOrder: true },
  ];
  const rows: TableRow[] = [
    { id: "one", cells: { title: text("Atlas"), copies: { text: "12", form: "number" } } },
  ];
  const host = await inPage(() => h(TableBlock, { name: "Loans", columns, rows, texts: WORDS }), {
    width: "600px",
    "margin-left": "48px",
  });
  const name = one("thead th:last-child", HTMLTableCellElement, host);
  const button = one("button", HTMLButtonElement, name);
  const first = one("tbody td:last-child", HTMLTableCellElement, host);

  button.focus();

  expect({
    beforeTheEndOfTheLines: [
      name.getBoundingClientRect().right - wordsOf(one("bdi", HTMLElement, name)).right,
      first.getBoundingClientRect().right - wordsOf(first).right,
    ].map((room) => Math.round(room * 2) / 2),
    focused: document.activeElement === button,
    whole: ringIsWhole(button),
  }).toEqual({ beforeTheEndOfTheLines: [4, 4], focused: true, whole: true });
});
