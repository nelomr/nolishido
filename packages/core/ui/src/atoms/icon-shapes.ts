// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The icons that the package draws, by the names of Lucide. */
export type IconName =
  | "check"
  | "info"
  | "chevron-down"
  | "chevron-up"
  | "chevrons-up-down"
  | "panel-left-close"
  | "panel-left-open";

export type IconShape =
  | { readonly element: "path"; readonly d: string }
  | { readonly element: "circle"; readonly cx: number; readonly cy: number; readonly r: number }
  | {
      readonly element: "rect";
      readonly x: number;
      readonly y: number;
      readonly width: number;
      readonly height: number;
      readonly rx: number;
    };

/** The shapes of each icon on a grid of 24 by 24, with the numbers of Lucide. */
export const ICON_SHAPES: Readonly<Record<IconName, readonly IconShape[]>> = {
  check: [{ element: "path", d: "M20 6 9 17l-5-5" }],
  info: [
    { element: "circle", cx: 12, cy: 12, r: 10 },
    { element: "path", d: "M12 16v-4" },
    { element: "path", d: "M12 8h.01" },
  ],
  "chevron-down": [{ element: "path", d: "m6 9 6 6 6-6" }],
  "chevron-up": [{ element: "path", d: "m18 15-6-6-6 6" }],
  "chevrons-up-down": [
    { element: "path", d: "m7 15 5 5 5-5" },
    { element: "path", d: "m7 9 5-5 5 5" },
  ],
  "panel-left-close": [
    { element: "rect", x: 3, y: 3, width: 18, height: 18, rx: 2 },
    { element: "path", d: "M9 3v18" },
    { element: "path", d: "m16 15-3-3 3-3" },
  ],
  "panel-left-open": [
    { element: "rect", x: 3, y: 3, width: 18, height: 18, rx: 2 },
    { element: "path", d: "M9 3v18" },
    { element: "path", d: "m14 9 3 3-3 3" },
  ],
};
