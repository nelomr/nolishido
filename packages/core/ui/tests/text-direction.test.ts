// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { EVERY_STATE, placesOf } from "./component-examples.ts";
import { drawnTexts, isolatedContents, readMarkup } from "./rendered-markup.ts";

/** What goes wrong when every text of a state is written from right to left. */
const problemsIn = async (state: (typeof EVERY_STATE)[number]): Promise<string[]> => {
  const { id, draw, namesOnly } = state;
  const places = await placesOf(state);
  const texts = new Map(places.map((place, index) => [place, `نص رقم ${index + 1}.`]));
  const root = readMarkup(await draw((place) => texts.get(place) ?? place));
  const drawn = drawnTexts(root);
  const given = [...texts.values()];

  const missing = [...texts]
    .filter(([place]) => !namesOnly.includes(place))
    .filter(([, text]) => !drawn.some((run) => run.text.includes(text)))
    .map(([place]) => `${id}: the ${place} is not shown`);
  const loose = drawn
    .filter(({ text, isolation }) => isolation === null && given.some((one) => text.includes(one)))
    .map(({ text }) => `${id}: not isolated: ${text}`);
  const crowded = isolatedContents(root)
    .filter((content) => !given.includes(content))
    .map((content) => `${id}: isolated with something else: ${content}`);

  return [...missing, ...loose, ...crowded];
};

test("Every text is isolated", async () => {
  const problems = await Promise.all(EVERY_STATE.map(problemsIn));

  expect(problems.flat()).toEqual([]);
});
