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

/** A line made of pieces: its words and its values, each in the order in which they are read. */
interface PiecedLine {
  readonly words: readonly string[];
  readonly values: readonly string[];
}

const piecedLines = (id: string, text: Text): PiecedLine[] => {
  const lines = TEXT_LINES.get(id.replace("TextBlock, ", ""));
  return (lines?.(text) ?? []).flatMap((line) => {
    if (line.kind === "note") {
      return [];
    }
    const of = (kind: "words" | "value") =>
      line.pieces.filter((piece) => piece.kind === kind).map((piece) => piece.text.trim());
    return [{ words: of("words"), values: of("value") }];
  });
};

const isWithin = (element: MarkupElement | null, outer: MarkupElement): boolean =>
  element !== null && (element === outer || isWithin(element.parent, outer));

const same = (one: readonly string[], other: readonly string[]): boolean =>
  JSON.stringify(one) === JSON.stringify(other);

/**
 * What the isolates of whole lines hold. The words of one line share an isolate, and each of its
 * values is in one of its own inside it: a value that is loose among the words is not such a line.
 */
const lineContents = (drawn: readonly DrawnText[], lines: readonly PiecedLine[]): string[] =>
  drawn
    .flatMap(({ isolation }) => (isolation === null ? [] : [isolation]))
    .filter((isolate) => {
      const own = drawn.filter(({ isolation }) => isolation === isolate);
      const inner = drawn.filter(
        ({ isolation }) => isolation !== isolate && isWithin(isolation, isolate),
      );
      const textsOf = (runs: readonly DrawnText[]): string[] => runs.map(({ text }) => text);
      const [words, values] = [textsOf(own), textsOf(inner)];
      return lines.some((line) => same(line.words, words) && same(line.values, values));
    })
    .map(textOf);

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
    piecedLines(id, (place) => texts.get(place) ?? place),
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
