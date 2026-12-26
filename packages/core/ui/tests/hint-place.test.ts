// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { placeHint } from "../src/atoms/hint-place.ts";

/** A name of 24 px, this far from the top of a window of 640. */
const at = (top: number, wanted: number) => ({ top, bottom: top + 24, windowHeight: 640, wanted });

/** The side that is taken, and whether what is given to the help is some of the room of that side. */
const placed = (top: number, wanted: number) => {
  const { under, room } = placeHint(at(top, wanted));
  const side = under ? 640 - top - 24 : top;
  return { under, room: room > 0 && room <= side };
};

test("Help over the name where it fits, also with more room under it", () => {
  expect(placed(200, 100)).toEqual({ under: false, room: true });
});

test("Help under the name when it does not fit over it and there is more room there", () => {
  expect(placed(40, 100)).toEqual({ under: true, room: true });
});

test("Help over the name when it fits on neither side and there is more room over it", () => {
  expect(placed(500, 900)).toEqual({ under: false, room: true });
});
