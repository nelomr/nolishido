// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { FieldsBlock, type ShownField, type ValueForm } from "../src/index.ts";
import {
  drawnTexts,
  elementsByTag,
  elementsIn,
  type MarkupElement,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";

const field = (id: string, label: string, text: string, form: ValueForm): ShownField => ({
  id,
  label,
  value: { text, form },
});

const drawn = async (fields: readonly ShownField[], dataLang?: string): Promise<MarkupElement> =>
  readMarkup(await rendered(FieldsBlock, { fields, dataLang }));

/** The names and the values of the lists of the block, in the order in which they are read. */
const pairs = (root: MarkupElement): string[][] =>
  elementsByTag(root, "dl")
    .flatMap(elementsIn)
    .filter(({ tag }) => tag === "dt" || tag === "dd")
    .map((element) => [element.tag, textOf(element)]);

test("Three forms", async () => {
  const root = await drawn([
    field("price", "Fine", "0.50", "number"),
    field("branch", "Branch", "Old town", "text"),
    field("reader", "Last reader", "not available", "missing"),
  ]);

  expect(drawnTexts(root).map(({ text }) => text)).toEqual([
    "Fine",
    "0.50",
    "Branch",
    "Old town",
    "Last reader",
    "not available",
  ]);
});

test("Value that looks like something else", async () => {
  const root = await drawn([
    field("mark", "Mark", "<b>x</b>", "text"),
    field("record", "Record", "https://books.example/1", "text"),
  ]);
  const made = elementsIn(root).filter(
    ({ tag, attributes }) => tag === "b" || tag === "a" || attributes.has("href"),
  );

  expect({ read: drawnTexts(root).map(({ text }) => text), made }).toEqual({
    read: ["Mark", "<b>x</b>", "Record", "https://books.example/1"],
    made: [],
  });
});

test("Names and values", async () => {
  const root = await drawn([
    field("loans", "Books on loan", "12", "number"),
    field("reader", "Last reader", "not available", "missing"),
  ]);

  expect({ lists: elementsByTag(root, "dl").length, read: pairs(root) }).toEqual({
    lists: 1,
    read: [
      ["dt", "Books on loan"],
      ["dd", "12"],
      ["dt", "Last reader"],
      ["dd", "not available"],
    ],
  });
});

test("Two fields with one name", async () => {
  const root = await drawn([
    field("first", "Copies", "3", "number"),
    field("second", "Copies", "5", "number"),
  ]);

  expect(pairs(root)).toEqual([
    ["dt", "Copies"],
    ["dd", "3"],
    ["dt", "Copies"],
    ["dd", "5"],
  ]);
});

/** The language that an element is marked with, by itself or by what is around it. */
const languageOf = (element: MarkupElement | null): string =>
  element === null ? "none" : (element.attributes.get("lang") ?? languageOf(element.parent));

/** The language of each text that is drawn. */
const languages = (root: MarkupElement): Record<string, string> =>
  Object.fromEntries(
    elementsIn(root).flatMap((element) =>
      element.children
        .filter((child) => typeof child === "string")
        .filter((text) => text.trim() !== "")
        .map((text) => [text.trim(), languageOf(element)] as const),
    ),
  );

test("Data in another language", async () => {
  const fields = [field("loans", "Livres prêtés", "douze", "text")];

  expect({
    inFrench: languages(await drawn(fields, "fr")),
    notSaid: languages(await drawn(fields)),
  }).toEqual({
    inFrench: { "Livres prêtés": "fr", douze: "fr" },
    notSaid: { "Livres prêtés": "none", douze: "none" },
  });
});
