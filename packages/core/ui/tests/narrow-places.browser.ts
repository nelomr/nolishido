// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Parts in a place narrower, or wider, than what they hold.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import {
  AppButton,
  AppNotice,
  FieldRow,
  NamedValue,
  ScreenHeader,
  TextInput,
} from "../src/index.ts";
import {
  appStyleFirst,
  every,
  inPage,
  linesOf,
  one,
  passes,
  scrollsSideways,
  usePage,
  wordsOf,
} from "./in-page.ts";

usePage();

test("Narrow row", async () => {
  await page.viewport(800, 600);
  await inPage(() => h("dl", h(FieldRow, { label: "Copies", value: "Three" })), {
    width: "350px",
  });

  const label = one("dt", HTMLElement).getBoundingClientRect();
  const value = one("dd", HTMLElement).getBoundingClientRect();

  expect({
    under: value.top >= label.bottom,
    sidesApart: value.left - label.left,
    width: value.width,
  }).toEqual({ under: true, sidesApart: 0, width: 350 });
});

/** The words of a text of an element that are drawn in more than one line. */
const brokenWords = (element: Element): string[] => {
  const text = document.createTreeWalker(element, NodeFilter.SHOW_TEXT).nextNode();
  const words = text?.textContent?.split(" ") ?? [];
  let from = 0;
  return words.filter((word) => {
    const range = document.createRange();
    range.setStart(text ?? element, from);
    range.setEnd(text ?? element, from + word.length);
    from += word.length + 1;
    // Where a line wraps, an engine also gives an empty box, at the end of the line before.
    const boxes = [...range.getClientRects()].filter(({ width }) => width > 0);
    return new Set(boxes.map(({ top }) => Math.round(top))).size > 1;
  });
};

test("Unit with its words whole", async () => {
  await page.viewport(320, 600);
  appStyleFirst(":root { font-size: 200%; }");
  const unit = "copies for every thousand living readers";
  const host = await inPage(
    () => h(TextInput, { modelValue: "", label: "Copies", size: "short", unit }),
    { width: "288px" },
  );
  const field = one("input", HTMLInputElement, host);
  const described = field.getAttribute("aria-describedby")?.split(" ")[0] ?? "";
  const drawn = one(`#${CSS.escape(described)}`, HTMLElement, host);
  const end = host.getBoundingClientRect().right;

  expect({
    unit: drawn.textContent,
    broken: brokenWords(drawn),
    sideways: scrollsSideways(),
    outOfTheColumn: every("*", host).filter(
      (element) => element.getBoundingClientRect().right > end + 0.5,
    ),
  }).toEqual({ unit, broken: [], sideways: false, outOfTheColumn: [] });
});

test("Unit longer than its place", async () => {
  await page.viewport(800, 600);
  const host = await inPage(
    () =>
      ["kg", "k".repeat(60)].map((unit) =>
        h(TextInput, { modelValue: "12", label: "Weight", unit }),
      ),
    { width: "200px" },
  );
  const column = host.getBoundingClientRect();

  const seen = every("input", host).map((field) => {
    // What describes the field begins with its unit.
    const described = field.getAttribute("aria-describedby")?.split(" ")[0] ?? "";
    const unit = one(`#${CSS.escape(described)}`, HTMLElement, host);
    const fieldBox = field.getBoundingClientRect();
    const unitBox = unit.getBoundingClientRect();
    return {
      beside:
        unitBox.left >= fieldBox.right &&
        unitBox.top < fieldBox.bottom + unitBox.height &&
        unitBox.bottom > fieldBox.top - unitBox.height,
      whole: unit.scrollWidth <= unit.clientWidth && unitBox.right <= column.right + 0.5,
      lines: linesOf(unit) > 1 ? "several" : "one",
      fieldWider: fieldBox.width > unitBox.width,
    };
  });

  const each = { beside: true, whole: true, fieldWider: true };
  expect(seen).toEqual([
    { ...each, lines: "one" },
    { ...each, lines: "several" },
  ]);
});

test("Long notice", async () => {
  await page.viewport(1200, 600);
  appStyleFirst(".wide-notice { max-width: 50rem; }");
  const text = "The catalogue has not answered yet. ".repeat(8);
  const widthIn = async (place: string, name?: string): Promise<number> => {
    const host = await inPage(() => h(AppNotice, { tone: "neutral", text, class: name }), {
      width: place,
    });
    return one('[role="group"]', HTMLElement, host).getBoundingClientRect().width;
  };

  expect({
    inAWidePlace: await widthIn("1000px"),
    inANarrowPlace: await widthIn("300px"),
    withAClassOfTheApp: await widthIn("1000px", "wide-notice"),
  }).toEqual({ inAWidePlace: 1000, inANarrowPlace: 300, withAClassOfTheApp: 800 });
});

test("Notice as wide as what it says", async () => {
  await page.viewport(1200, 600);
  const column = 60 * Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  const measuredWith = async (text: string) => {
    const host = await inPage(() => h(AppNotice, { tone: "neutral", text }), { width: "60rem" });
    const box = one('[role="group"]', HTMLElement, host);
    const words = one("p", HTMLParagraphElement, host);
    const { right, width } = box.getBoundingClientRect();
    const style = getComputedStyle(box);
    const inside =
      Number.parseFloat(style.paddingRight) + Number.parseFloat(style.borderRightWidth);
    return {
      width: Math.round(width),
      // What is left at the right of the words, beside what the box keeps inside.
      spare: Math.round(right - inside - wordsOf(words).right),
      lines: linesOf(words),
    };
  };

  const few = await measuredWith("The catalogue is closed.");
  const long = await measuredWith("The catalogue has not answered yet. ".repeat(8));

  expect({
    few: { narrower: few.width < column, spare: few.spare, lines: few.lines },
    long: { width: long.width, broken: long.lines > 1 },
  }).toEqual({
    few: { narrower: true, spare: 0, lines: 1 },
    long: { width: column, broken: true },
  });
});

test("Title in the same place, whatever is beside it", async () => {
  await page.viewport(800, 600);
  const beside = [
    { props: {} },
    { props: { note: "Nothing sent yet" } },
    { props: {}, aside: () => h(AppButton, { label: "Edit the details of this record" }) },
  ];
  /** Where the text of each title and the line under it are, from the top of their header. */
  const placesIn = async (width: string) => {
    const host = await inPage(
      () =>
        beside.map(({ props, aside }) =>
          h(ScreenHeader, { title: "Details", ...props }, aside ? { aside } : {}),
        ),
      { width },
    );
    const headers = every(".screen-header", host).map((header) => {
      const words = document.createRange();
      words.selectNodeContents(one("h1", HTMLElement, header));
      const { top, bottom } = header.getBoundingClientRect();
      // The line is the last thing of the header, so it moves with its end.
      return { text: words.getBoundingClientRect().top - top, line: bottom - top };
    });
    const title = every("h1", host)[2]?.getBoundingClientRect();
    const control = one("button", HTMLElement, host).getBoundingClientRect();
    return {
      controlUnderTheTitle: control.top >= (title?.bottom ?? Number.NaN),
      texts: new Set(headers.map(({ text }) => text)).size,
      lines: headers.map(({ line }) => line),
      text: headers[0]?.text,
    };
  };

  const wide = await placesIn("700px");
  const narrow = await placesIn("260px");

  expect({
    wide: {
      controlUnderTheTitle: wide.controlUnderTheTitle,
      texts: wide.texts,
      lines: new Set(wide.lines).size,
    },
    narrow: { controlUnderTheTitle: narrow.controlUnderTheTitle, texts: narrow.texts },
    sameTextAtBothWidths: narrow.text === wide.text,
  }).toEqual({
    wide: { controlUnderTheTitle: false, texts: 1, lines: 1 },
    narrow: { controlUnderTheTitle: true, texts: 1 },
    sameTextAtBothWidths: true,
  });
});

/** What describes a field at the place given, counting from its unit. */
const describing = (field: Element, index: number): HTMLElement => {
  const id = field.getAttribute("aria-describedby")?.split(" ")[index] ?? "";
  return one(`#${CSS.escape(id)}`, HTMLElement);
};

test("Short and long", async () => {
  await page.viewport(800, 600);
  const shownIn = async (width: string) => {
    const short = {
      modelValue: "12",
      labelledBy: "name-of-the-weight",
      size: "short" as const,
      unit: "kg",
      hint: "As it is on the scales",
      hintLabel: "What to write",
    };
    const host = await inPage(
      () => [
        h("span", { id: "name-of-the-weight" }, "Weight"),
        h(TextInput, short),
        h(TextInput, { modelValue: "", label: "Title" }),
      ],
      { width },
    );
    const [first, second] = every("input", host);
    const unit = first === undefined ? new DOMRect() : describing(first, 0).getBoundingClientRect();
    const box = first?.getBoundingClientRect() ?? new DOMRect();
    const button = one("button", HTMLElement, host).getBoundingClientRect();
    /** Whether something begins after another, on its line and no more than a gap away. */
    const rightAfter = (next: DOMRect, before: DOMRect): boolean =>
      next.left >= before.right - 0.5 &&
      next.left - before.right <= 8.5 &&
      next.top < before.bottom &&
      next.bottom > before.top;
    return {
      short: Math.round(box.width),
      unitRightAfter: rightAfter(unit, box),
      buttonRightAfter: rightAfter(button, unit),
      long: Math.round(second?.getBoundingClientRect().width ?? Number.NaN),
    };
  };

  const wide = await shownIn("40rem");
  const narrow = await shownIn("20rem");

  const after = { unitRightAfter: true, buttonRightAfter: true };
  expect({ wide, narrow }).toEqual({
    wide: { short: 160, ...after, long: 448 },
    narrow: { short: 160, ...after, long: 320 },
  });
});

test("Field with no error", async () => {
  await page.viewport(800, 600);
  const error = shallowRef<string>();
  const host = await inPage(
    () => [
      h("span", { id: "name-of-the-shelf" }, "Shelf"),
      h(
        "div",
        h(TextInput, { modelValue: "", labelledBy: "name-of-the-shelf", error: error.value }),
      ),
    ],
    { width: "40rem" },
  );
  const field = one("input", HTMLInputElement, host);
  const place = one("div", HTMLDivElement, host);
  const heights = () => [
    place.getBoundingClientRect().height,
    field.getBoundingClientRect().height,
  ];

  const [without, box] = heights();
  error.value = "Write the three letters of a shelf";
  await nextTick();
  const [withOne] = heights();
  const told = describing(field, 0).getBoundingClientRect();
  const taken = told.bottom - field.getBoundingClientRect().bottom;

  expect({
    without,
    grownBy: Math.round((withOne ?? Number.NaN) - (without ?? Number.NaN)),
    errorUnderTheBox: Math.round(told.top - field.getBoundingClientRect().bottom),
  }).toEqual({ without: box, grownBy: Math.round(taken), errorUnderTheBox: 4 });
});

/** A value of 75 characters with no space. */
const LONG_VALUE = "catalogue.9f2c4e8a1b7d3f60a5c8e2d4b6f901837a2c4e6b8d0f1a3c5e7b9d2f4a6c8e015";

test("Card and help in a narrow window", async () => {
  await page.viewport(320, 600);
  const name = "Illustrated Atlas of the Northern Coasts";
  const value = {
    name,
    value: LONG_VALUE,
    label: `${name}, show its whole value`,
    copyLabel: "Copy",
    copiedLabel: "Copied",
  };
  const field = {
    modelValue: "",
    label: "Shelf mark",
    hint: "Three letters and then four figures. ".repeat(5),
    hintLabel: "What to write",
  };
  const host = await inPage(
    () => [
      h("p", h(NamedValue, value, { default: () => `The library calls it “${name}”.` })),
      h(TextInput, field),
    ],
    { "padding-inline": "16px" },
  );
  /** What a button opens: how much it keeps of 16 px at each side, and how far before its name. */
  const openedBy = async (label: string, begins: () => number) => {
    const button = one(`button[aria-label="${label}"]`, HTMLButtonElement, host);
    await userEvent.click(button);
    await passes(0);
    const opens = button.getAttribute("aria-controls") ?? "";
    const box = one(`#${CSS.escape(opens)}`, HTMLElement, host).getBoundingClientRect();
    const right = document.documentElement.clientWidth - box.right;
    return {
      seen: box.width > 0,
      atTheLeft: Math.min(16, Math.round(box.left)),
      atTheRight: Math.min(16, Math.round(right)),
      beforeItsName: Math.max(0, Math.round(begins() - box.left)),
    };
  };

  const card = await openedBy(
    value.label,
    () => one("p button", HTMLElement, host).getBoundingClientRect().left,
  );
  const help = await openedBy(field.hintLabel, () => wordsOf(one("label", HTMLElement, host)).left);

  const kept = { seen: true, atTheLeft: 16, atTheRight: 16, beforeItsName: 0 };
  expect({ card, help }).toEqual({ card: kept, help: kept });
});

test("Long value in a field", async () => {
  await page.viewport(800, 600);
  const host = await inPage(
    () => h(TextInput, { modelValue: LONG_VALUE, label: "Catalogue entry" }),
    { width: "40rem" },
  );
  const field = one("input", HTMLInputElement, host);
  // No box of the page tells where an input draws its ellipsis, so what the engine is told to draw
  // at the end of a value that does not fit is what can be read. The engine leaves it out by itself
  // while the field has the focus.
  expect({
    focused: document.activeElement === field,
    fits: field.scrollWidth <= field.clientWidth,
    endsWith: getComputedStyle(field).textOverflow,
    value: field.value,
  }).toEqual({ focused: false, fits: false, endsWith: "ellipsis", value: LONG_VALUE });
});
