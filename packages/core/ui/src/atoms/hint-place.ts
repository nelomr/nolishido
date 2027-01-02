// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * Numbers in px: the sides of what the help goes by, how high the help wants to be, what is free
 * between its button and the end of the column, and how wide the help is beside the button.
 */
export interface HintMeasures {
  readonly top: number;
  readonly bottom: number;
  readonly windowHeight: number;
  readonly wanted: number;
  readonly free: number;
  readonly width: number;
}

/** Where the help goes with respect to its button and its field. */
export type HintSide = "beside" | "under" | "over";

/** What is kept at each side: 4 to what it goes by and 8 to the window. */
const KEPT = 12;

/** Beside when it fits there; else under, unless it does not fit there and there is more room over. */
export const placeHint: (measures: HintMeasures) => {
  readonly side: HintSide;
  readonly room: number;
} = ({ top, bottom, windowHeight, wanted, free, width }) => {
  const level = windowHeight - top - KEPT;
  if (free > 0 && width <= free && wanted <= level) {
    return { side: "beside", room: level };
  }
  const above = top - KEPT;
  const below = windowHeight - bottom - KEPT;
  const under = wanted <= below || below > above;
  return { side: under ? "under" : "over", room: Math.max(under ? below : above, 0) };
};
