// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** Numbers in px: how far a page has gone, how high its window is, and how high the whole of it. */
export interface PageMeasures {
  readonly scrolled: number;
  readonly windowHeight: number;
  readonly pageHeight: number;
}

/** What a browser can leave of a page that is at its end, with its zoom. */
const NOTHING_LEFT = 2;

/** Whether something of the page is still left under the window. */
export const hasMoreBelow: (measures: PageMeasures) => boolean = ({
  scrolled,
  windowHeight,
  pageHeight,
}) => pageHeight - windowHeight - scrolled > NOTHING_LEFT;
