// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** Numbers in px: the sides of the name that the help goes by, and how high the help wants to be. */
export interface HintMeasures {
  readonly top: number;
  readonly bottom: number;
  readonly windowHeight: number;
  readonly wanted: number;
}

/** What is kept at each side: 4 to the name and 8 to the window. */
const KEPT = 12;

/** Over the name, unless the help does not fit there and there is more room under it. */
export const placeHint: (measures: HintMeasures) => {
  readonly under: boolean;
  readonly room: number;
} = ({ top, bottom, windowHeight, wanted }) => {
  const above = top - KEPT;
  const below = windowHeight - bottom - KEPT;
  const under = wanted > above && below > above;
  return { under, room: Math.max(under ? below : above, 0) };
};
