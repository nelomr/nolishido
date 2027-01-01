// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { TextBlock, type TextLine, type ValueForm } from "../src/index.ts";
import {
  childElements,
  drawnTexts,
  elementsIn,
  type MarkupElement,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";

const drawn = async (lines: readonly TextLine[], dataLang?: string): Promise<MarkupElement> =>
  readMarkup(await rendered(TextBlock, { lines, dataLang }));

const valueAlone = (text: string, form: ValueForm): TextLine => ({
  kind: "sentence",
  pieces: [{ kind: "value", text, form }],
});

const said = (kind: "sentence" | "item", words: string, value: string): TextLine => ({
  kind,
  pieces: [
    { kind: "words", text: words },
    { kind: "value", text: value, form: "number" },
  ],
});

test("Three forms", async () => {
  const root = await drawn([
    valueAlone("0.50", "number"),
    valueAlone("Old town", "text"),
    valueAlone("not available", "missing"),
  ]);

  expect(drawnTexts(root).map(({ text }) => text)).toEqual(["0.50", "Old town", "not available"]);
});

test("Value that looks like something else", async () => {
  const root = await drawn([
    valueAlone("<b>x</b>", "text"),
    valueAlone("https://books.example/1", "text"),
  ]);
  const made = elementsIn(root).filter(
    ({ tag, attributes }) => tag === "b" || tag === "a" || attributes.has("href"),
  );

  expect({ read: drawnTexts(root).map(({ text }) => text), made }).toEqual({
    read: ["<b>x</b>", "https://books.example/1"],
    made: [],
  });
});

const PARTS = new Set(["div", "p", "ul", "ol", "li"]);

/** What is read, in order: the text of each part, and each list with its items. */
const reading = (element: MarkupElement): unknown[] => {
  if (element.tag === "ul" || element.tag === "ol") {
    return [{ list: childElements(element).map(textOf) }];
  }
  if (elementsIn(element).some(({ tag }) => PARTS.has(tag))) {
    return childElements(element).flatMap(reading);
  }
  return textOf(element) === "" ? [] : [textOf(element)];
};

test("Lists apart", async () => {
  const root = await drawn([
    said("sentence", "Books on loan: ", "12"),
    said("item", "Atlases: ", "3"),
    said("item", "Maps: ", "9"),
    { kind: "note", text: "Only the first are listed." },
    said("sentence", "Books waiting: ", "4"),
    said("item", "Globes: ", "1"),
    said("item", "Novels: ", "5"),
    said("item", "Scores: ", "2"),
  ]);

  expect(reading(root)).toEqual([
    "Books on loan: 12",
    { list: ["Atlases: 3", "Maps: 9"] },
    "Only the first are listed.",
    "Books waiting: 4",
    { list: ["Globes: 1", "Novels: 5", "Scores: 2"] },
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
  const note = "Only the first are listed.";
  const root = await drawn(
    [said("sentence", "Livres prêtés : ", "12"), { kind: "note", text: note }],
    "fr",
  );

  expect(languages(root)).toEqual({ "Livres prêtés :": "fr", "12": "fr", [note]: "none" });
});
