// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { EVERY_STATE, placesOf } from "./drawn-examples.ts";
import { drawnTexts, elementsByTag, readMarkup } from "./rendered-markup.ts";

/** Markup of its own for each place, so one draw of a state tells all its texts apart. */
const markupFor = (place: string): string => `<img src=x alt=${place} onerror=alert(1)>`;

/** What goes wrong when the texts of a state are written as markup. */
const problemsOf = async (state: (typeof EVERY_STATE)[number]): Promise<string[]> => {
  const { id, draw, namesOnly } = state;
  const places = await placesOf(state);
  // One draw for them all: a draw for each would cost the rows of a table times its texts.
  const root = readMarkup(await draw(markupFor));
  const texts = drawnTexts(root);
  const elements = elementsByTag(root, "img").length;
  const hidden = places.filter(
    (place) =>
      !namesOnly.includes(place) && !texts.some(({ text }) => text.includes(markupFor(place))),
  );

  return [
    ...(elements > 0 ? [`${id}: a text becomes an element`] : []),
    ...hidden.map((place) => `${id}: the ${place} is not shown`),
  ];
};

test("Markup in a text", async () => {
  const problems = await Promise.all(EVERY_STATE.map(problemsOf));

  expect(problems.flat()).toEqual([]);
});
