// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import { type RadioOption, RadioList, SelectField } from "../src/index.ts";
import {
  appStyleFirst,
  every,
  inPage,
  linesOf,
  nth,
  one,
  scrollsSideways,
  settledList,
  usePage,
  wordsOf,
} from "./in-page.ts";
import { loadPackageFonts } from "./package-fonts.ts";

usePage();

test("Radio that the app refuses", async () => {
  const told: string[] = [];
  const options = [
    { id: "atlas", label: "Atlas" },
    { id: "maps", label: "Maps" },
  ];
  // The app keeps its choice, whatever it is told.
  await inPage(() =>
    h(RadioList, {
      modelValue: "atlas",
      legend: "Pick one",
      groups: [{ options }],
      "onUpdate:modelValue": (id: string) => told.push(id),
    }),
  );
  const pressRefused = async (): Promise<boolean[]> => {
    await userEvent.click(nth("label", 1));
    await nextTick();
    return every("input").map((radio) => radio.matches(":checked"));
  };

  const first = await pressRefused();
  const again = await pressRefused();

  expect({ first, again, told }).toEqual({
    first: [true, false],
    again: [true, false],
    told: ["maps", "maps"],
  });
});

/** A list of an app that keeps what it is told. */
const listIn = async (
  options: readonly RadioOption[],
  width: string,
  box: Readonly<Record<string, string>> = {},
  attributes: Readonly<Record<string, string>> = {},
): Promise<HTMLElement> => {
  const chosen = shallowRef(options[0]?.id ?? "");
  return inPage(
    () =>
      h(RadioList, {
        ...attributes,
        modelValue: chosen.value,
        legend: "Pick one",
        groups: [{ options }],
        "onUpdate:modelValue": (id: string) => (chosen.value = id),
      }),
    { ...box, width },
  );
};

/** What a radio names with an attribute, in its own list: two lists of a page can share their ids. */
const namedIn = (radio: Element, attribute: string): HTMLElement =>
  one(
    `#${CSS.escape(radio.getAttribute(attribute)?.split(" ")[0] ?? "")}`,
    HTMLElement,
    radio.closest("fieldset") ?? document,
  );

/** The title and the second line of each option of a list. */
const linesOfOptions = (host: HTMLElement) =>
  every("input", host).map((radio) => ({
    title: namedIn(radio, "aria-labelledby"),
    note: namedIn(radio, "aria-describedby"),
  }));

test("Second line beside the title and under it", async () => {
  await page.viewport(1000, 700);
  const options = [
    { id: "atlases", label: "Atlases and maps", note: "Of every land" },
    {
      id: "papers",
      label: "Newspapers and journals of this town and the whole county",
      note: "Those of last month",
    },
    { id: "poems", label: "Poems", note: "From every century" },
  ];
  /** Where each second line is with respect to its title, in a column of a width. */
  const placedIn = async (width: string) => {
    const host = await listIn(options, width);
    const end = host.getBoundingClientRect().right;
    const placed = linesOfOptions(host).map(({ title, note }) => {
      const [name, second] = [wordsOf(title), wordsOf(note)];
      return {
        left: Math.round(second.left),
        beside: second.left >= name.right && second.top < name.bottom,
        under: second.top >= name.bottom - 0.5 && Math.abs(second.left - name.left) < 0.5,
        cut: Math.max(name.right, second.right) > end + 0.5,
      };
    });
    const contained = every("*", host).filter(
      (element) => getComputedStyle(element).containerType !== "normal",
    );
    return {
      beside: placed.map(({ beside }) => beside),
      under: placed.map(({ under }) => under),
      places: new Set(placed.map(({ left }) => left)).size,
      cut: placed.some(({ cut }) => cut) || scrollsSideways(),
      contained: contained.length,
    };
  };

  const wide = await placedIn("900px");
  const narrow = await placedIn("300px");

  expect({
    wide: { beside: wide.beside, places: wide.places, cut: wide.cut },
    narrow: { under: narrow.under, places: narrow.places, cut: narrow.cut },
    contained: wide.contained + narrow.contained,
  }).toEqual({
    wide: { beside: [true, true, true], places: 1, cut: false },
    narrow: { under: [true, true, true], places: 1, cut: false },
    contained: 0,
  });
});

/** The colour that a token of the package gives in the page. */
const colourOf = (token: string): string => {
  const probe = document.createElement("span");
  probe.style.setProperty("color", `var(${token})`);
  document.body.append(probe);
  const { color } = getComputedStyle(probe);
  probe.remove();
  return color;
};

test("Options with no boxes", async () => {
  await page.viewport(800, 600);
  const options = [
    { id: "atlas", label: "Atlas" },
    { id: "maps", label: "Maps" },
  ];
  const host = await inPage(
    () => h(RadioList, { modelValue: "atlas", legend: "Pick one", groups: [{ options }] }),
    { width: "400px", "margin-left": "48px" },
  );
  const column = host.getBoundingClientRect();
  const text = wordsOf(one("legend", HTMLLegendElement, host)).left;
  const none = "rgba(0, 0, 0, 0)";

  const rows = every("input", host).map((radio) => {
    const row = radio.closest("label") ?? radio;
    const style = getComputedStyle(row);
    const box = row.getBoundingClientRect();
    return {
      radioFromTheText: Math.round(radio.getBoundingClientRect().left - text),
      // A transparent edge is what forced colours show.
      edge: { colour: style.borderTopColor, there: Number.parseFloat(style.borderTopWidth) > 0 },
      ground: style.backgroundColor,
      out: { left: column.left - box.left >= 12, right: box.right - column.right >= 12 },
    };
  });

  const each = {
    radioFromTheText: 0,
    edge: { colour: none, there: true },
    out: { left: true, right: true },
  };
  expect(rows).toEqual([
    { ...each, ground: colourOf("--color-accent-tint") },
    { ...each, ground: none },
  ]);
});

/** How wide the words of an element are, and on how many lines. */
const roomOf = (element: Element) => ({
  width: Math.round(wordsOf(element).width * 10) / 10,
  lines: linesOf(element),
});

/** The words of the second option of an open select, after which the select is closed. */
const openedAndMeasured = async (control: HTMLElement) => {
  control.focus();
  await userEvent.keyboard("{Enter}");
  await settledList();
  const room = roomOf(nth('[role="option"] bdi', 1));
  await userEvent.keyboard("{Escape}");
  await expect.poll(() => every('[role="listbox"]').length).toBe(0);
  return room;
};

test("Chosen and not chosen", async () => {
  await page.viewport(400, 600);
  const long = "Newspapers of the last month, and older ones";
  const options = [
    { id: "atlas", label: "Atlas" },
    { id: "papers", label: long, note: "Ask at the desk for those of other years" },
  ];
  const chosen = shallowRef("atlas");
  const selects = await inPage(
    () =>
      h(SelectField, {
        modelValue: chosen.value,
        label: "Shelf",
        options,
        "onUpdate:modelValue": (id: string) => (chosen.value = id),
      }),
    { width: "200px" },
  );
  const control = one('[role="combobox"]', HTMLElement, selects);
  const list = await listIn(options, "300px");
  const inTheList = () => {
    const radio = nth("fieldset input", 1);
    return {
      title: roomOf(namedIn(radio, "aria-labelledby")),
      note: roomOf(namedIn(radio, "aria-describedby")),
    };
  };
  expect(list.querySelectorAll("input")).toHaveLength(2);

  const before = { select: await openedAndMeasured(control), radio: inTheList() };
  chosen.value = "papers";
  await userEvent.click(nth("fieldset label", 1));
  await nextTick();
  const after = { select: await openedAndMeasured(control), radio: inTheList() };

  expect(after).toEqual(before);
});

/** Where the words of each second line are with respect to those of their title. */
const secondLinesOf = (host: HTMLElement) => {
  const end = one("fieldset", HTMLFieldSetElement, host).getBoundingClientRect().right;
  return linesOfOptions(host).map(({ title, note }) => {
    const [name, second] = [wordsOf(title), wordsOf(note)];
    return {
      titleLines: linesOf(title),
      beside: second.left >= name.right - 0.5 && second.top < name.bottom - 0.5,
      under: second.top >= name.bottom - 0.5 && Math.abs(second.left - name.left) <= 0.5,
      fromTheTitle: second.left - name.left,
      left: second.left,
      cut: Math.max(name.right, second.right) > end + 0.5 || scrollsSideways(),
    };
  });
};

test("Short second lines in a list as wide as its content", async () => {
  await loadPackageFonts();
  await page.viewport(800, 700);
  const options = [
    { id: "atlases", label: "Atlases", note: "Of every land" },
    { id: "poems", label: "Poems", note: "From every century" },
  ];
  /** A list that takes the width of its content, in a place of a width. */
  const placedIn = async (width: string) => {
    const column = { display: "flex", "flex-direction": "column", "align-items": "flex-start" };
    const placed = secondLinesOf(await listIn(options, width, column));
    const [first] = placed;
    return {
      beside: placed.map(({ beside }) => beside),
      under: placed.map(({ under }) => under),
      atOnePlace: placed.every(({ left }) => Math.abs(left - (first?.left ?? 0)) <= 0.5),
      cut: placed.some(({ cut }) => cut),
    };
  };

  const wide = await placedIn("620px");
  const narrow = await placedIn("480px");

  const whole = { atOnePlace: true, cut: false };
  expect({ wide, narrow }).toEqual({
    wide: { ...whole, beside: [true, true], under: [false, false] },
    narrow: { ...whole, beside: [false, false], under: [true, true] },
  });
});

/** A title of 54 letters: longer than the column of the titles, and shorter than a row of 480 px. */
const LONG_TITLE = "Newspapers and journals of the town and the old county";

test("Long title over its second line", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  const options = [{ id: "papers", label: LONG_TITLE, note: "Those of last month" }];

  const placed = secondLinesOf(await listIn(options, "480px"));

  expect(placed.map(({ titleLines, under, cut }) => ({ titleLines, under, cut }))).toEqual([
    { titleLines: 1, under: true, cut: false },
  ]);
});

test("Column of titles of the app", async () => {
  await loadPackageFonts();
  await page.viewport(1200, 700);
  appStyleFirst(".library-titles { --radio-list-title-width: 25rem; }");
  const options = [
    { id: "papers", label: LONG_TITLE, note: "Those of last month" },
    { id: "atlases", label: "Atlases and maps", note: "Of every land" },
    { id: "poems", label: "Poems", note: "From every century" },
  ];

  const host = await listIn(options, "1100px", {}, { class: "library-titles" });

  const placed = secondLinesOf(host);
  const root = getComputedStyle(document.documentElement);
  // The second lines begin after the column that the app says and the room between the two.
  const after =
    25 * Number.parseFloat(root.fontSize) + Number.parseFloat(root.getPropertyValue("--space-4"));
  expect({
    titleLines: placed.map(({ titleLines }) => titleLines),
    beside: placed.map(({ beside }) => beside),
    beginningElsewhere: placed
      .map(({ fromTheTitle }) => Math.round(fromTheTitle * 10) / 10)
      .filter((from) => Math.abs(from - after) > 0.5),
    cut: placed.some(({ cut }) => cut),
  }).toEqual({
    titleLines: [1, 1, 1],
    beside: [true, true, true],
    beginningElsewhere: [],
    cut: false,
  });
});

test("List narrower than a second line asks for", async () => {
  await loadPackageFonts();
  await page.viewport(400, 600);
  const note = "Of every land and every sea, read at the long tables";

  const placed = secondLinesOf(await listIn([{ id: "atlases", label: "Atlases", note }], "200px"));

  expect(placed.map(({ under, cut }) => ({ under, cut }))).toEqual([{ under: true, cut: false }]);
});
