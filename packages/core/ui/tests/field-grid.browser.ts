// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Fields side by side, as a browser lays them out.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h } from "vue";

import { FieldGrid, SelectField, TextArea, TextInput } from "../src/index.ts";
import { appStyleFirst, every, inPage, linesOf, one, settledList, usePage } from "./in-page.ts";

usePage();

test("Columns that fit the place", async () => {
  await page.viewport(1200, 600);
  appStyleFirst(".short-fields { --field-grid-min: 10rem; --field-grid-max: 12rem; }");
  const fields = () =>
    ["Title", "Author", "Year", "Shelf", "Copies"].map((label) =>
      h(TextInput, { modelValue: "", label }),
    );
  /** How many columns the fields are in, and how wide a field is. */
  const columnsIn = async (place: string, name?: string) => {
    const host = await inPage(() => h(FieldGrid, { class: name }, fields), { width: place });
    const boxes = every("input", host).map((field) => field.getBoundingClientRect());
    return {
      columns: new Set(boxes.map(({ left }) => Math.round(left))).size,
      widths: [...new Set(boxes.map(({ width }) => Math.round(width)))],
    };
  };

  expect({
    wide: await columnsIn("1100px"),
    middle: await columnsIn("600px"),
    forOne: await columnsIn("400px"),
    narrow: await columnsIn("200px"),
    withTheWidthsOfTheApp: await columnsIn("600px", "short-fields"),
  }).toEqual({
    wide: { columns: 4, widths: [257] },
    middle: { columns: 2, widths: [288] },
    forOne: { columns: 1, widths: [320] },
    narrow: { columns: 1, widths: [200] },
    withTheWidthsOfTheApp: { columns: 3, widths: [184] },
  });
});

const rounded = (values: readonly number[]): number[] => values.map((value) => Math.round(value));

const elementOf = (field: Element, attribute: string): Element => {
  const id = field.getAttribute(attribute)?.split(" ")[0] ?? "";
  const found = document.getElementById(id);
  if (found === null) {
    throw new Error(`Nothing is named by ${attribute}`);
  }
  return found;
};

/** What names a field, seen over it. */
const nameOf = (field: Element): Element =>
  field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement
    ? (field.labels?.[0] ?? field)
    : elementOf(field, "aria-labelledby");

/** From where the words of its name end to where a field starts. */
const toItsName = (field: Element): number => {
  const words = document.createRange();
  words.selectNodeContents(nameOf(field));
  return field.getBoundingClientRect().top - words.getBoundingClientRect().bottom;
};

test("Names of one, two and three lines side by side", async () => {
  await page.viewport(1200, 600);
  // The first field is outside the grid: one app gives each field its own id.
  const host = await inPage(
    () => [
      h(TextInput, { modelValue: "", label: "Year" }),
      h(FieldGrid, () => [
        h(TextInput, {
          modelValue: "",
          label: "Year",
          hint: "The year of the first printing, as written on the back of the title page",
        }),
        h(TextArea, {
          modelValue: "",
          label:
            "What the reader should be told about the state of this copy, its cover and its pages, when it is lent",
          hint: "It can be left empty",
        }),
        h(SelectField, {
          modelValue: "",
          label: "The branch where the reader will collect the book",
          options: [],
        }),
        h(TextInput, {
          modelValue: "",
          label: "Shelf",
          error: "Write the three letters of a shelf of this branch, such as those of the atlases",
        }),
      ]),
    ],
    { width: "1100px" },
  );
  const [alone, ...fields] = every('input, textarea, [role="combobox"]', host);
  const [ofAFieldAlone] = rounded(alone === undefined ? [] : [toItsName(alone)]);
  const under = fields.filter((field) => field.hasAttribute("aria-describedby"));

  // Where each box starts and how high it is, and where what is under one starts.
  const boxes = fields.map((field) => {
    const { top, height } = field.getBoundingClientRect();
    return rounded([top, height]).join(" ");
  });
  const underThem = under.map((field) =>
    Math.round(elementOf(field, "aria-describedby").getBoundingClientRect().top),
  );

  expect({
    linesOfTheNames: fields.map((field) => linesOf(nameOf(field))),
    boxes: new Set(boxes).size,
    underThem: new Set(underThem).size,
    toTheirNames: rounded(fields.map(toItsName)),
  }).toEqual({
    linesOfTheNames: [1, 3, 2, 1],
    boxes: 1,
    underThem: 1,
    toTheirNames: [ofAFieldAlone, ofAFieldAlone, ofAFieldAlone, ofAFieldAlone],
  });
});

test("List of a select beside a longer field", async () => {
  await page.viewport(1200, 600);
  const host = await inPage(
    () =>
      h(FieldGrid, () => [
        h(TextInput, {
          modelValue: "",
          label: "Year",
          hint: "The year of the first printing, as written on the back of the title page",
        }),
        h(SelectField, {
          modelValue: "central",
          label: "Branch",
          options: [{ id: "central", label: "Central library" }],
        }),
      ]),
    { width: "600px" },
  );
  const control = one('[role="combobox"]', HTMLElement, host);

  await userEvent.click(control);
  const list = await settledList();

  expect(
    Math.round(list.getBoundingClientRect().top - control.getBoundingClientRect().bottom),
  ).toBe(4);
});
