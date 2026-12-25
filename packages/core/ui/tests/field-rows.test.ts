// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { AppButton, FieldRow } from "../src/index.ts";
import {
  childElements,
  descriptionOf,
  elementsByTag,
  type MarkupElement,
  markedTexts,
  nameOfButton,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";

/** The terms and descriptions of a list; HTML lets one `div` group them, and no deeper element. */
const entriesOf = (list: MarkupElement): string[] =>
  childElements(list)
    .flatMap((child) => (child.tag === "div" ? childElements(child) : [child]))
    .filter(({ tag }) => tag === "dt" || tag === "dd")
    .map((entry) => `${entry.tag}: ${textOf(entry)}`);

test("Label and value", async () => {
  const list = { render: () => h("dl", [h(FieldRow, { label: "Version", value: "0.5.0" })]) };

  const lists = elementsByTag(readMarkup(await rendered(list)), "dl");

  expect(lists.map(entriesOf)).toEqual([["dt: Version", "dd: 0.5.0"]]);
});

test("Something else in the place of the value", async () => {
  const slots = {
    default: () => [h("bdi", "Old town"), " ", h(AppButton, { label: "Change" })],
  };
  const list = { render: () => h("dl", [h(FieldRow, { label: "Branch" }, slots)]) };

  const root = readMarkup(await rendered(list));
  const buttons = elementsByTag(root, "dd").flatMap((value) => elementsByTag(value, "button"));

  expect({
    entries: elementsByTag(root, "dl").map(entriesOf),
    buttonsInTheDescription: buttons.map((button) => nameOfButton(root, button)),
  }).toEqual({
    entries: [["dt: Branch", "dd: Old town Change"]],
    buttonsInTheDescription: ["Change"],
  });
});

test("Buttons of two rows", async () => {
  const slots = {
    default: ({ labelId }: { labelId: string }) =>
      h(AppButton, { label: "Change", "aria-describedby": labelId }),
  };
  const list = {
    render: () =>
      h("dl", [h(FieldRow, { label: "Branch" }, slots), h(FieldRow, { label: "Copies" }, slots)]),
  };

  const root = readMarkup(await rendered(list));
  const buttons = elementsByTag(root, "button").map((button) => ({
    name: nameOfButton(root, button),
    description: descriptionOf(root, button),
  }));

  expect(buttons).toEqual([
    { name: "Change", description: "Branch" },
    { name: "Change", description: "Copies" },
  ]);
});

test("Row with a label of data", async () => {
  const props = { label: "Ville", labelLang: "fr", value: "Not set" };

  const root = readMarkup(await rendered(FieldRow, props));

  expect(markedTexts(root)).toEqual([{ lang: "fr", text: "Ville" }]);
});
