// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { type Text, TEXT_LINES } from "./component-examples.ts";
import { EVERY_STATE, placesOf } from "./drawn-examples.ts";
import {
  type DrawnText,
  drawnTexts,
  isolatedContents,
  type MarkupElement,
  readMarkup,
  textOf,
} from "./rendered-markup.ts";

/** Two texts are the same but for how much space is in a row. */
const collapsed = (text: string): string => text.replaceAll(/\s+/g, " ").trim();

/** A value in the middle of its line, told apart from the words around it. */
const asValue = (text: string): string => `\u0000${collapsed(text)}\u0000`;

/** How each line of a state reads: its words and its values, in the order in which they are read. */
const linesGiven = (id: string, text: Text): string[] => {
  const lines = TEXT_LINES.get(id.replace("TextBlock, ", ""));
  return (lines?.(text) ?? [])
    .flatMap((line) => (line.kind === "note" ? [] : [line.pieces]))
    .map((pieces) =>
      pieces.map(({ kind, text: part }) => (kind === "value" ? asValue(part) : part)).join(""),
    )
    .map(collapsed);
};

const isWithin = (element: MarkupElement | null, outer: MarkupElement): boolean =>
  element !== null && (element === outer || isWithin(element.parent, outer));

/** What an element reads, where each isolate of `values` inside it is a value. */
const readingOf = (element: MarkupElement, values: ReadonlySet<MarkupElement>): string =>
  element.children
    .map((child) => {
      if (typeof child === "string") {
        return child;
      }
      return values.has(child) ? asValue(textOf(child)) : readingOf(child, values);
    })
    .join("");

/** What holds a value and no more than the signs next to it: no letter and no digit. */
const isValueWithSigns = (element: MarkupElement, values: ReadonlySet<MarkupElement>): boolean =>
  /^[^\p{L}\p{N}\0]*\0[^\0]+\0[^\p{L}\p{N}\0]*$/u.test(readingOf(element, values));

/**
 * What the isolates of whole lines hold, and those of a value with its signs. The words of a line can
 * be drawn in several texts, so they are read joined. Each of its values is alone in an isolate of its
 * own: one that is loose among the words, or among its signs, makes the line read otherwise.
 */
const lineContents = (drawn: readonly DrawnText[], lines: readonly string[]): string[] => {
  const isolates = [...new Set(drawn.flatMap(({ isolation }) => isolation ?? []))];
  const insideOf = (outer: MarkupElement): MarkupElement[] =>
    isolates.filter((each) => each !== outer && isWithin(each, outer));
  const innermost = new Set(isolates.filter((isolate) => insideOf(isolate).length === 0));
  return isolates
    .filter((isolate) => lines.includes(collapsed(readingOf(isolate, innermost))))
    .flatMap((isolate) => [
      isolate,
      ...insideOf(isolate).filter((each) => isValueWithSigns(each, innermost)),
    ])
    .map(textOf);
};

/** What goes wrong when every text of a state is written from right to left. */
const problemsIn = async (state: (typeof EVERY_STATE)[number]): Promise<string[]> => {
  const { id, draw, namesOnly } = state;
  const places = await placesOf(state);
  const texts = new Map(places.map((place, index) => [place, `نص رقم ${index + 1}.`]));
  const root = readMarkup(await draw((place) => texts.get(place) ?? place));
  const drawn = drawnTexts(root);
  const given = [...texts.values()];
  const shared = lineContents(
    drawn,
    linesGiven(id, (place) => texts.get(place) ?? place),
  );

  const missing = [...texts]
    .filter(([place]) => !namesOnly.includes(place))
    .filter(([, text]) => !drawn.some((run) => run.text.includes(text)))
    .map(([place]) => `${id}: the ${place} is not shown`);
  const loose = drawn
    .filter(({ text, isolation }) => isolation === null && given.some((one) => text.includes(one)))
    .map(({ text }) => `${id}: not isolated: ${text}`);
  const crowded = isolatedContents(root)
    .filter((content) => !given.includes(content) && !shared.includes(content))
    .map((content) => `${id}: isolated with something else: ${content}`);

  return [...missing, ...loose, ...crowded];
};

test("Every text is isolated", async () => {
  const problems = await Promise.all(EVERY_STATE.map(problemsIn));

  expect(problems.flat()).toEqual([]);
});
