// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import { type RadioOption, RadioList, SelectField } from "../src/index.ts";
import {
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
const listIn = async (options: readonly RadioOption[], width: string): Promise<HTMLElement> => {
  const chosen = shallowRef(options[0]?.id ?? "");
  return inPage(
    () =>
      h(RadioList, {
        modelValue: chosen.value,
        legend: "Pick one",
        groups: [{ options }],
        "onUpdate:modelValue": (id: string) => (chosen.value = id),
      }),
    { width },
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
