// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { placeAcross, placeDown } from "../src/molecules/select-place.ts";

test("Little room under the control", () => {
  // A control of 32 px that ends 12 px over the bottom, and a list of 20 options at its most height.
  const place = placeDown({ top: 436, bottom: 468, windowHeight: 480, wanted: 352 });

  // Over the control, with 4 px to it and 8 px to the top of the window.
  expect(place).toEqual({ over: true, room: 424 });
});

test("Control at the right of the window", () => {
  // A control of 160 px that ends 12 px before the right side, and a list at its most width.
  const place = placeAcross({ left: 468, right: 628, windowWidth: 640, wanted: 384 });

  // At the end of the control, so wider than it, with 4 px and 8 px kept before the left side.
  expect(place).toEqual({ atEnd: true, room: 616 });
});
