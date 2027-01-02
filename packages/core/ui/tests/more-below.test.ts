// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { hasMoreBelow } from "../src/molecules/more-below.ts";

/** A page of 1,200 px in a window of 600, with this much left under the window. */
const withLeft = (left: number) => ({ scrolled: 600 - left, windowHeight: 600, pageHeight: 1200 });

test("More below while more than 2 px are left", () => {
  expect({
    atTheStart: hasMoreBelow(withLeft(600)),
    threeLeft: hasMoreBelow(withLeft(3)),
    twoLeft: hasMoreBelow(withLeft(2)),
    atTheEnd: hasMoreBelow(withLeft(0)),
    fits: hasMoreBelow({ scrolled: 0, windowHeight: 600, pageHeight: 400 }),
  }).toEqual({ atTheStart: true, threeLeft: true, twoLeft: false, atTheEnd: false, fits: false });
});
