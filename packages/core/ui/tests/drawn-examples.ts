// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Each state of every component drawn to text, for the rules that all of them keep.
import { h } from "vue";

import { type ComponentState, EXAMPLES, type Text } from "./component-examples.ts";
import { rendered } from "./rendered-markup.ts";
import { openWindow } from "./window-width.ts";

type Draw = (text: Text) => Promise<string>;

const drawn =
  ({ drawing, windowWidth }: ComponentState): Draw =>
  (text) => {
    if (windowWidth !== undefined) {
      openWindow(windowWidth);
    }
    const { component, props, slots } = drawing(text);
    return rendered({ render: () => h(component, props, slots) });
  };

export const EVERY_STATE = EXAMPLES.flatMap(({ component, states, namesOnly = [] }) =>
  states.map((state) => ({ id: `${component}, ${state.name}`, draw: drawn(state), namesOnly })),
);

/** The places a state takes a text for, found by drawing it once. */
export const placesOf = async ({ draw }: { readonly draw: Draw }): Promise<string[]> => {
  const places = new Set<string>();
  await draw((place) => {
    places.add(place);
    return place;
  });
  return [...places];
};
