// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** Numbers in px. */
export interface Down {
  readonly top: number;
  readonly bottom: number;
  readonly windowHeight: number;
  readonly wanted: number;
}

/** Numbers in px. */
export interface Across {
  readonly left: number;
  readonly right: number;
  readonly windowWidth: number;
  readonly wanted: number;
}

/** What is kept at each side: 4 to the control and 8 to the window. */
const KEPT = 12;

/** Under the control, unless the list does not fit there and there is more room over it. */
export const placeDown: (measures: Down) => { readonly over: boolean; readonly room: number } = ({
  top,
  bottom,
  windowHeight,
  wanted,
}) => {
  const under = windowHeight - bottom - KEPT;
  const above = top - KEPT;
  const over = wanted > under && above > under;
  return { over, room: Math.max(over ? above : under, 0) };
};

/** From the left side of the control, unless it does not fit and there is more room to its left. */
export const placeAcross: (measures: Across) => {
  readonly atEnd: boolean;
  readonly room: number;
} = ({ left, right, windowWidth, wanted }) => {
  const fromStart = windowWidth - left - KEPT;
  const fromEnd = right - KEPT;
  const atEnd = wanted > fromStart && fromEnd > fromStart;
  return { atEnd, room: Math.max(atEnd ? fromEnd : fromStart, 0) };
};
