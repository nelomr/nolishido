// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { EVERY_STATE, placesOf } from "./component-examples.ts";
import { drawnTexts, elementsByTag, readMarkup } from "./rendered-markup.ts";

const MARKUP = "<img src=x onerror=alert(1)>";

/** What goes wrong when one text of a state is written as markup. */
const problemsWith = async (
  { id, draw, namesOnly }: (typeof EVERY_STATE)[number],
  target: string,
): Promise<string[]> => {
  const root = readMarkup(await draw((place) => (place === target ? MARKUP : `plain ${place}`)));
  const shown =
    namesOnly.includes(target) || drawnTexts(root).some(({ text }) => text.includes(MARKUP));

  return [
    ...(elementsByTag(root, "img").length > 0 ? [`${id}: the ${target} becomes an element`] : []),
    ...(shown ? [] : [`${id}: the ${target} is not shown`]),
  ];
};

test("Markup in a text", async () => {
  const problems = await Promise.all(
    EVERY_STATE.map(async (state) => {
      const places = await placesOf(state);
      return (await Promise.all(places.map((place) => problemsWith(state, place)))).flat();
    }),
  );

  expect(problems.flat()).toEqual([]);
});
