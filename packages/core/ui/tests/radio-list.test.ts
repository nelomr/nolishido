// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { RadioList } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  groupsIn,
  type MarkupElement,
  markedTexts,
  nameOfGroup,
  readMarkup,
  rendered,
  visibleNameOfField,
} from "./rendered-markup.ts";

const listOf = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(RadioList, props));

const radiosIn = (element: MarkupElement): MarkupElement[] =>
  elementsByTag(element, "input").filter(({ attributes }) => attributes.get("type") === "radio");

test("Options under their groups", async () => {
  const groups = [
    {
      label: "Fiction",
      options: [
        { id: "novels", label: "Novels" },
        { id: "poems", label: "Poems" },
      ],
    },
    {
      label: "Reference",
      options: [
        { id: "atlases", label: "Atlases" },
        { id: "almanacs", label: "Almanacs" },
      ],
    },
  ];

  const root = await listOf({ modelValue: "atlases", legend: "Pick one", groups });
  const radios = radiosIn(root);
  const names = new Set(radios.map(({ attributes }) => attributes.get("name") ?? ""));

  expect({
    lists: groupsIn(root).map((list) => ({
      name: nameOfGroup(root, list),
      groups: groupsIn(list).map((group) => ({
        name: nameOfGroup(root, group),
        radios: radiosIn(group).map((radio) => visibleNameOfField(root, radio)),
      })),
    })),
    oneName: names.size === 1 && !names.has(""),
    checked: radios.map(({ attributes }) => attributes.has("checked")),
  }).toEqual({
    lists: [
      {
        name: "Pick one",
        groups: [
          { name: "Fiction", radios: ["Novels", "Poems"] },
          { name: "Reference", radios: ["Atlases", "Almanacs"] },
        ],
      },
    ],
    oneName: true,
    checked: [false, false, true, false],
  });
});

test("Option with a badge", async () => {
  const atlas = { id: "atlas", label: "Atlas", note: "Maps of every land", badge: "read only" };

  const root = await listOf({ modelValue: "", legend: "Book", groups: [{ options: [atlas] }] });
  const radios = radiosIn(root).map((radio) => ({
    name: visibleNameOfField(root, radio),
    description: descriptionOf(root, radio),
  }));

  expect(radios).toEqual([{ name: "Atlas", description: "Maps of every land read only" }]);
});

test("Radio option with an example of data", async () => {
  const option = {
    id: "cartes",
    label: "Cartes anciennes",
    lang: "fr",
    note: "Plan de Lyon",
    noteLang: "fr",
    noteLead: "For example:",
    badge: "read only",
  };
  const groups = [{ label: "Collections", lang: "fr", options: [option] }];

  const root = await listOf({ modelValue: "", legend: "Shelf", groups });

  expect(markedTexts(root)).toEqual([
    { lang: "fr", text: "Collections" },
    { lang: "fr", text: "Cartes anciennes" },
    { lang: "fr", text: "Plan de Lyon" },
  ]);
});
